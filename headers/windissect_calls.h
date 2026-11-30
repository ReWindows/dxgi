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
if (live_timestamp != 2902569428U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "ea0aca214c25454abccd9d2d143f1c1cd2c506b7a69d2de1f80f50bf25096407"; }

// RVA 0x2150; ?RecordHRESULTAlwaysLongWideMessage@@YAJJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULTAlwaysLongWideMessage(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2150U)));
    return target(p0, p1);
}

// RVA 0x222C; ?IsDriverUpdateInProgress@CDXGIBaseAdapter@@QEAAJAEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_IsDriverUpdateInProgress(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x222CU)));
    return target(self, p0);
}

// RVA 0x2680; ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2680U)));
    return target(self, p0, p1, p2);
}

// RVA 0x280C; ??$IsSequential@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x280CU)));
    return target(self);
}

// RVA 0x2CA0; ?Present@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CA0U)));
    return target(self, p0, p1);
}

// RVA 0x3140; ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGISwapChain4__Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3140U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3570; ?PresentImpl@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImpl(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3570U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x39C0; ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x3DC0; ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4610; ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4610U)));
    return target(self, p0);
}

// RVA 0x4790; ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4790U)));
    return target(self, p0);
}

// RVA 0x4A10; ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithKernel(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A10U)));
    target(self, p0, p1);
}

// RVA 0x4C80; ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_IsDesktopAccessible(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C80U)));
    return target(self, p0);
}

// RVA 0x4CF0; ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF0U)));
    return target(self, p0);
}

// RVA 0x5220; ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5220U)));
    return target(self, p0);
}

// RVA 0x54E0; ?NTStatusToHResult@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_NTStatusToHResult(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E0U)));
    return target(p0);
}

// RVA 0x57F0; ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z; PDB internal.
inline void CModule_RecordJournalImpl(void* self, std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57F0U)));
    target(self, p0, p1, p2);
}

// RVA 0x6930; ?PresentFullscreenFlip@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@0IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentFullscreenFlip(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6930U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6C2C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____9fdf827d633f777f(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C2CU)));
    return target(p0);
}

// RVA 0x6C90; ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@Z@Z; PDB internal.
inline void SAdapterDesc_FillInDesc(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C90U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x73E0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_7ec2360c680c72fd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E0U)));
    return target(self);
}

// RVA 0x7E90; ?IsRemoteDevice@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDevice() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E90U)));
    return target();
}

// RVA 0x7EE4; ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdaptersWorker(void* self, const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8650; ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterBlocked(void* self, const void* p0, void* p1) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8650U)));
    return target(self, p0, p1);
}

// RVA 0x87A8; ?IsRemoteDeviceUsingXddmOutputs@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDeviceUsingXddmOutputs() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87A8U)));
    return target();
}

// RVA 0x893C; ?DXGIThrowFailure@@YAXJ@Z; PDB internal.
inline void global_DXGIThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x893CU)));
    target(p0);
}

// RVA 0x897C; ?EnumAdapterImpl@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter1@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapterImpl(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x897CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x8C48; ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C48U)));
    return target(p0);
}

// RVA 0x8CD0; ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CD0U)));
    return target(self, p0, p1);
}

// RVA 0x8E28; ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputsImpl(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E28U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9258; ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9258U)));
    return target(p0);
}

// RVA 0x9FC0; ?CompatValue@@YAHPEBDPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatValue(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FC0U)));
    return target(p0, p1);
}

// RVA 0xA160; ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z; PDB internal.
inline void CDXGIAdapter_SetOrdinalAndTakeRef(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA160U)));
    target(self, p0, p1, p2);
}

// RVA 0xA540; ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_TakeRef(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA540U)));
    target(self, p0, p1);
}

// RVA 0xABE0; ?CompatString@@YAHPEBDPEA_KPEAD_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatString(const void* p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABE0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xADF8; ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_LoadThunks(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADF8U)));
    return target(self);
}

// RVA 0xBCB0; ?OpenAdapter@CDXGIAdapter@@IEAAXXZ; PDB internal.
inline void CDXGIAdapter_OpenAdapter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCB0U)));
    target(self);
}

// RVA 0xC18C; ?CompatValueImpl@@YAHPEBDPEA_K_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompatValueImpl(const void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(const void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC18CU)));
    return target(p0, p1, p2);
}

// RVA 0xC884; ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_DoesProcessHaveAnyAdapterBlockList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC884U)));
    return target();
}

// RVA 0xCD28; ?GetActivePathAndMode@CDXGIOutput@@QEAAJAEAUDISPLAYCONFIG_PATH_INFO@@AEAUDISPLAYCONFIG_MODE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetActivePathAndMode(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD28U)));
    return target(self, p0, p1);
}

// RVA 0xD060; ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD060U)));
    return target(self, p0, p1);
}

// RVA 0xD280; ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD280U)));
    return target(self, p0);
}

// RVA 0xD4C8; ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutputImpl(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD4C8U)));
    return target(self, p0, p1);
}

// RVA 0xD6B0; ?IsHwndUnderlying@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndUnderlying(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6B0U)));
    return target(self);
}

// RVA 0xD6D0; ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIFactory@@@ATL@@PEAVCDXGIAdapter@@PEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetContainedOutputHwnd(void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD6D0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD8F0; ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD8F0U)));
    return target(self);
}

// RVA 0xDA68; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e1c6cdd49e85e292(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDA68U)));
    return target(p0);
}

// RVA 0xDAF0; ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDAF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xE294; ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ConvertNTStatusToHResult(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE294U)));
    return target(self, p0);
}

// RVA 0xE364; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____bec54200b2aceff7(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE364U)));
    return target(p0);
}

// RVA 0xE3B0; ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE3B0U)));
    return target(self);
}

// RVA 0xE4B4; ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckExclusiveOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE4B4U)));
    return target(self);
}

// RVA 0xE544; ?IsRemoteXddmOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsRemoteXddmOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE544U)));
    return target(self);
}

// RVA 0xE564; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____23f350a7f6a67631(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE564U)));
    return target(p0);
}

// RVA 0xE5B0; ?GetAdapterHandle@CDXGIOutput@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetAdapterHandle(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE5B0U)));
    return target(self);
}

// RVA 0xE698; ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCapsInternal(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE698U)));
    return target(self, p0, p1, p2);
}

// RVA 0xE958; ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_DriverSupportsKernelOverlayCaps(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE958U)));
    return target(self);
}

// RVA 0xEA04; ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsMPOAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEA04U)));
    return target(self);
}

// RVA 0xEAB0; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2147024809__f3d0f0ae2e8998b0(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAB0U)));
    return target(p0);
}

// RVA 0xEB10; ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEB10U)));
    return target(self, p0, p1, p2);
}

// RVA 0xF7D0; ?HRESULTFromNTSTATUS@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HRESULTFromNTSTATUS(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF7D0U)));
    return target(p0);
}

// RVA 0xF890; ?IsIndirectOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIndirectOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF890U)));
    return target(self);
}

// RVA 0xF8B0; ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_void__class_CDXGIOutput__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF8B0U)));
    return target(p0, p1, p2);
}

// RVA 0xF920; ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_ExplicitSynch(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF920U)));
    target(self, p0);
}

// RVA 0xFBD0; ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenDDAAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFBD0U)));
    return target(self);
}

// RVA 0xFC70; ??$IsFlipModel@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFC70U)));
    return target(self);
}

// RVA 0xFCE0; ?IncrementPresentCount@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_IncrementPresentCount(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFCE0U)));
    target(self);
}

// RVA 0x100A0; ?PresentImplCore@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEAUPresentResultActions@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImplCore(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x100A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x13090; ?ValidatePresent@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ValidatePresent(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, const void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13090U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x13C0C; ?IsDwmVailSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDwmVailSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13C0CU)));
    return target(self);
}

// RVA 0x13C54; ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryImpl(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13C54U)));
    return target(p0, p1);
}

// RVA 0x13E34; ?IsProcessDWM@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsProcessDWM() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13E34U)));
    return target();
}

// RVA 0x13EF0; ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13EF0U)));
    return target(p0);
}

// RVA 0x13FB4; ?Initialize@CDXGIFactory@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_Initialize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13FB4U)));
    return target(self, p0);
}

// RVA 0x142B0; ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl1(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x142B0U)));
    return target(p0, p1);
}

// RVA 0x1459C; ?Init@CComCriticalSection@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCriticalSection_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1459CU)));
    return target(self);
}

// RVA 0x145CC; ?FinalConstruct@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x145CCU)));
    return target(self);
}

// RVA 0x147B8; ?Lock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCritSecLock_class_ATL__CComCriticalSection__Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x147B8U)));
    return target(self);
}

// RVA 0x14B9C; ?NotifyAll@NotificationRegistry@@QEBAXXZ; PDB internal.
inline void NotificationRegistry_NotifyAll(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14B9CU)));
    target(self);
}

// RVA 0x14C84; ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Notify(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14C84U)));
    return target(self);
}

// RVA 0x14DE0; ?IsModernApp@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsModernApp() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14DE0U)));
    return target();
}

// RVA 0x14EEC; ?SampleAdapters@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdapters(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14EECU)));
    return target(self);
}

// RVA 0x156DC; ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x156DCU)));
    return target(self, p0);
}

// RVA 0x15A10; ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15A10U)));
    return target(p0, p1);
}

// RVA 0x16324; ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z; PDB internal.
inline void CAtlComModule_ExecuteObjectMain(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16324U)));
    target(self, p0);
}

// RVA 0x16520; ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16520U)));
    return target(self, p0);
}

// RVA 0x165C8; ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x165C8U)));
    return target(self);
}

// RVA 0x16600; ?InitializeSwapChainState@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainState(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16600U)));
    target(self, p0);
}

// RVA 0x16E90; ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16E90U)));
    return target(self, p0);
}

// RVA 0x16FD8; ?IsCrossAdapterResourceSupported@CDXGISwapChainWrapper@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChainWrapper_IsCrossAdapterResourceSupported(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FD8U)));
    return target(self);
}

// RVA 0x1703C; ?InitBuiltInEffects@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBuiltInEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1703CU)));
    target(self);
}

// RVA 0x17108; ?InitEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17108U)));
    target(self);
}

// RVA 0x17E44; ?InitializeSwapChainCompositionState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainCompositionState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17E44U)));
    target(self);
}

// RVA 0x17E9C; ?FinalConstruct@CDXGISwapChainApplicationClass@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainApplicationClass_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17E9CU)));
    target(self, p0);
}

// RVA 0x17F04; ?InitializeSwapChainWindowState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainWindowState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17F04U)));
    target(self);
}

// RVA 0x18074; ?RegisterSwapChainInGlobalModule@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterSwapChainInGlobalModule(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18074U)));
    target(self);
}

// RVA 0x180C0; ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z; PDB internal.
inline void CDXGISwapChain_CreateProxiesAndActivateFlip(void* self, const void* p0, bool p1, bool p2) {
    using Fn = void (*)(void*, const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    target(self, p0, p1, p2);
}

// RVA 0x183D0; ?InitializeSwapChainBuffers@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainBuffers(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x183D0U)));
    target(self, p0);
}

// RVA 0x18524; ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_CreateBuffers(void* self, void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18524U)));
    target(self, p0, p1, p2);
}

// RVA 0x19594; ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_RetrieveKMTHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19594U)));
    return target(p0);
}

// RVA 0x19660; ?BindToDwm@CDXGISwapChain@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_BindToDwm(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19660U)));
    return target(self);
}

// RVA 0x19D78; ?InitializeSwapChainDeviceState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainDeviceState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D78U)));
    target(self);
}

// RVA 0x1A07C; ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitDirectFlip(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A07CU)));
    target(self);
}

// RVA 0x1A540; ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A540U)));
    return target(self);
}

// RVA 0x1A7A0; ?IsIndirectDisplay@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectDisplay(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A7A0U)));
    return target(self);
}

// RVA 0x1A7E8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270523____aef8cb7b301dfbda(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A7E8U)));
    return target(p0);
}

// RVA 0x1A820; ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A820U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1A8F0; ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A8F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1A9C0; ?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetMetaData(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A9C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1AA3C; ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_HResultFromNT(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA3CU)));
    return target(p0);
}

// RVA 0x1AAA4; ?SetCurrentSwapchainBuffer@CD3D12Device@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetCurrentSwapchainBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AAA4U)));
    target(self, p0);
}

// RVA 0x1AB6C; ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireNextIndirectBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB6CU)));
    return target(self);
}

// RVA 0x1ACB0; ?UseProxyFlipCore@CDXGISwapChain@@AEBA_NPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlipCore(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ACB0U)));
    return target(self, p0);
}

// RVA 0x1ADD0; ?IsWaitForQueuedPresentPending@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWaitForQueuedPresentPending(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ADD0U)));
    return target(self);
}

// RVA 0x1AED0; ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_RotateBackBufferIdentities(void* self, const void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AED0U)));
    return target(self, p0, p1);
}

// RVA 0x1B230; ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper__RotateBackBufferIdentities(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B230U)));
    return target(self, p0);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIDeviceInternal3__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UIDXGIFenceInternal@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIFenceInternal__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIIndirectSwapChain__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B8FC; ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGILightweightDevice__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8FCU)));
    target(self);
}

// RVA 0x1B930; ?UseProxyFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B930U)));
    return target(self);
}

// RVA 0x1BA64; ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_AutomaticUnsychronizedFlips(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA64U)));
    return target(self);
}

// RVA 0x1BB40; ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWindowedInternal(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB40U)));
    return target(self);
}

// RVA 0x1BBE0; ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBE0U)));
    return target(self);
}

// RVA 0x1BC80; ?MaximizedWindowedModeFullscreenEnabled@@YA_NAEBUSAdapterDesc@@PEAVCDXGIFactory@@PEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedModeFullscreenEnabled(const void* p0, void* p1, const void* p2) {
    using Fn = bool (*)(const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC80U)));
    return target(p0, p1, p2);
}

// RVA 0x1BF40; ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipPresentToDWM(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, const void* p5, const void* p6, const void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF40U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x1D350; ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ComposePartialPresentation(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, const void* p4, const void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D350U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1DF00; ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__FlipPresentCore(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DF00U)));
    return target(self);
}

// RVA 0x1E930; ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_SynchronizeCurrentDisplayProperties(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E930U)));
    target(self);
}

// RVA 0x1EBD0; ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z; PDB internal.
inline void CDXGISwapChain_BltRegion(void* self, void* p0, void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EBD0U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1EE30; ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHRGN_Combine(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EE30U)));
    return target(self, p0, p1);
}

// RVA 0x1EE90; ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline void* AutoHRGN_Set(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EE90U)));
    return target(self, p0);
}

// RVA 0x1EF50; ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EF50U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1F030; ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F030U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1F1A0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F1A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1F53C; ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F53CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1F6A0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain_2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F6A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1F890; ?GetAppCompatString@@YAHPEA_KPEAD_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppCompatString(void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F890U)));
    return target(p0, p1, p2);
}

// RVA 0x1FBA4; ?OpenAppRegKey@@YAPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OpenAppRegKey(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FBA4U)));
    return target(p0);
}

// RVA 0x1FCA4; ?GetModuleInfo@@YA_NPEADPEA_K1@Z; PDB internal.
[[nodiscard]] inline bool global_GetModuleInfo(void* p0, void* p1, void* p2) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FCA4U)));
    return target(p0, p1, p2);
}

// RVA 0x1FDB8; ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z; PDB internal.
[[nodiscard]] inline bool global_FindAppRegKey(const void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5) {
    using Fn = bool (*)(const void*, void*, void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FDB8U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x20848; ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20848U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x209E4; ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMImpl(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x209E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x20B64; ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwndImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B64U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x20E40; ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x21040; ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21040U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x211EC; ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x211ECU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x21340; ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21340U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21524; ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ValidateSwapChainSource(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21524U)));
    return target(self, p0, p1);
}

// RVA 0x217F0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x217F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2180C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2180CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21AE0; ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21AE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21BB0; ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BB0U)));
    return target(self, p0, p1);
}

// RVA 0x21C38; ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C38U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x21FE8; ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z; PDB internal.
inline void CDXGIFactory_CreateSwapChainValidate(void* self, void* p0, void* p1, void* p2, bool p3, void* p4) {
    using Fn = void (*)(void*, void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FE8U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x226F8; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x226F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x22A5C; ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22A5CU)));
    return target(p0, p1, p2);
}

// RVA 0x22AD8; ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_InsertSwapChain(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22AD8U)));
    target(self, p0);
}

// RVA 0x22F00; ?CreateInstance@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22F00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x22F84; ?Set@CPrivateData@@IEAAXPEBXII@Z; PDB internal.
inline void CPrivateData_Set(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22F84U)));
    target(self, p0, p1, p2);
}

// RVA 0x23014; ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23014U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x23D0C; ?IsEnabled@?$CTelemetryThrottler@$01@@QEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CTelemetryThrottler_2__IsEnabled(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23D0CU)));
    return target(self, p0);
}

// RVA 0x24070; ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24070U)));
    return target(self, p0);
}

// RVA 0x241B0; ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x241B0U)));
    return target(self, p0);
}

// RVA 0x242E0; ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z; PDB internal.
[[nodiscard]] inline bool global_IsRectInSize(const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = bool (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x242E0U)));
    return target(p0, p1, p2);
}

// RVA 0x24350; ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIBaseAdapter_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24350U)));
    return target(self);
}

// RVA 0x243D0; ?SetDestSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x243D0U)));
    return target(self, p0, p1);
}

// RVA 0x244F0; ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x244F0U)));
    return target(self, p0, p1);
}

// RVA 0x24614; ?IsHdrEnabled@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsHdrEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24614U)));
    return target(self);
}

// RVA 0x246E4; ?GetPathId@CDXGIOutput@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetPathId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x246E4U)));
    return target(self);
}

// RVA 0x24CD0; ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x25000; ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAdapterAndSourceInfo(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25000U)));
    return target(p0);
}

// RVA 0x250B0; ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIBaseAdapter_InternalGetAdapterDesc(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x250B0U)));
    return target(self);
}

// RVA 0x25180; ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25180U)));
    return target(self, p0);
}

// RVA 0x25460; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_NoOp__class_NoOp___bddf6ed4ca9408fd(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25460U)));
    return target(p0);
}

// RVA 0x25748; ?LogSetMaximumFrameLatency@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@II@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetMaximumFrameLatency(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25748U)));
    target(self, p0, p1, p2);
}

// RVA 0x25880; ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25880U)));
    return target(self, p0);
}

// RVA 0x25900; ?IsMaximizedWindowedSwapEffectTransitionEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedSwapEffectTransitionEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25900U)));
    return target(self);
}

// RVA 0x2593C; ?MaximizedWindowedSwapEffectTransitionEnabled@@YA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedSwapEffectTransitionEnabled(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2593CU)));
    return target(p0);
}

// RVA 0x2596C; ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CModule_MaximizedWindowedSwapEffectTransition(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2596CU)));
    return target(self, p0);
}

// RVA 0x25A18; ?LogDeviceRemovalSupportStatus@CDXGITelemetryHelper@@QEAAX_NJ@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDeviceRemovalSupportStatus(void* self, bool p0, std::int32_t p1) {
    using Fn = void (*)(void*, bool, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25A18U)));
    target(self, p0, p1);
}

// RVA 0x25B00; ?LogSetFullscreenState@CDXGITelemetryHelper@@QEAAXPEBVCDXGISwapChain@@AEBU_LUID@@_NAEBUSetFullscreenStateTelemetryInfo@@AEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetFullscreenState(void* self, const void* p0, const void* p1, bool p2, const void* p3, const void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, const void*, const void*, bool, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25B00U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x25C7C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8f98036642fdab12(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25C7CU)));
    return target(self);
}

// RVA 0x25CB0; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2005270494__4fd5ef415ea0248c(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25CB0U)));
    return target(p0);
}

// RVA 0x25D20; ?IsMaximizedWindowedUpgradesEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedUpgradesEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25D20U)));
    return target(self);
}

// RVA 0x25DC0; ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25DC0U)));
    return target(self, p0);
}

// RVA 0x26B0C; ?SendStatusTelemetry@CDXGISwapChain@@IEBAX_N@Z; PDB internal.
inline void CDXGISwapChain_SendStatusTelemetry(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26B0CU)));
    target(self, p0);
}

// RVA 0x26BFC; ?LogSwapChainStatus@CDXGITelemetryHelper@@QEAAXAEBUSwapChainStatus@1@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSwapChainStatus(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26BFCU)));
    target(self, p0);
}

// RVA 0x26F30; ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26F30U)));
    return target(self, p0);
}

// RVA 0x2711C; ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFocusProxyWindow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2711CU)));
    target(self);
}

// RVA 0x27340; ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27340U)));
    return target(self, p0, p1);
}

// RVA 0x27AE0; ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27AE0U)));
    return target(self, p0);
}

// RVA 0x280D0; ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z; PDB internal.
inline void CDXGISwapChain_ResizeWindow(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x280D0U)));
    target(self, p0, p1);
}

// RVA 0x28358; ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z; PDB internal.
inline void CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, std::uint32_t p4, bool p5, void* p6) {
    using Fn = void (*)(void*, void*, const void*, void*, std::uint32_t, std::uint32_t, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28358U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2884C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@V?$Valid@$0MABOADDJ@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____43979bc0129c1658(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2884CU)));
    return target(p0);
}

// RVA 0x288A8; ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_CreateDriverCompatiblePrimary(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, const void* p6) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x288A8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x28DD0; ??$IsSequential@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28DD0U)));
    return target(self);
}

// RVA 0x28DF4; ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateAdditionalBackBuffer(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28DF4U)));
    target(self, p0);
}

// RVA 0x28F98; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____51483292643d85a4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28F98U)));
    return target(p0);
}

// RVA 0x2918C; ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenObjects(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, const void* p4) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2918CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x29868; ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseHybridFSSurfaces(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29868U)));
    target(self);
}

// RVA 0x29E54; ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeImpl(void* self, const void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29E54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2A760; ?GetDescImplFromGDI@CDXGIOutput@@AEAAXAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
inline void CDXGIOutput_GetDescImplFromGDI(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A760U)));
    target(self, p0, p1);
}

// RVA 0x2A920; ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z; PE export.
inline void global_ApplyCompatResolutionQuirking(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A920U)));
    target(p0, p1);
}

// RVA 0x2ACF4; ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktop(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ACF4U)));
    target(self, p0, p1);
}

// RVA 0x2AE04; ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z; PDB internal.
[[nodiscard]] inline bool global_ValidModeDesc(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = bool (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AE04U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2B6D0; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270524____c4dcc31ed7003331(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B6D0U)));
    return target(p0);
}

// RVA 0x2B7C0; ?IsBlockedOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsBlockedOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B7C0U)));
    return target(self);
}

// RVA 0x2B7E4; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____7a9e1fbf806af1ac(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B7E4U)));
    return target(p0);
}

// RVA 0x2B970; ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B970U)));
    return target(self, p0, p1);
}

// RVA 0x2CC08; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CC08U)));
    target(p0);
}

// RVA 0x2D6F0; ?ProcessVideoMemoryReporting@@YAXP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZIPEAU_D3DKMT_SEGMENTSIZEINFO@@@Z; PDB internal.
inline void global_ProcessVideoMemoryReporting(void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D6F0U)));
    target(p0, p1, p2);
}

// RVA 0x2D7D0; ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D7D0U)));
    target(self, p0);
}

// RVA 0x2DA40; ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA40U)));
    target(self);
}

// RVA 0x2DA40; ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA40U)));
    target(self);
}

// RVA 0x2DF24; ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF24U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2E948; ?ThrowFailure@@YAXJ@Z; PDB internal.
inline void global_ThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E948U)));
    target(p0);
}

// RVA 0x2ED48; ??4?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAAPEAUID3D12CommandQueue@@AEBV01@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12CommandQueue__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED48U)));
    return target(self, p0);
}

// RVA 0x2EE50; ?_InternalQueryInterface@CDXGISwapChainApplicationClass@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EE50U)));
    return target(self, p0, p1);
}

// RVA 0x2F814; ?ConstructSwapChain@CDXGISwapChainDWMLegacy@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainDWMLegacy_ConstructSwapChain(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F814U)));
    target(self, p0);
}

// RVA 0x2F890; ?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F890U)));
    return target(self, p0, p1);
}

// RVA 0x2F8F4; ?_InternalQueryInterface@CDXGIOutput@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F8F4U)));
    return target(self, p0, p1);
}

// RVA 0x2FA20; ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FA20U)));
    return target(self, p0, p1);
}

// RVA 0x2FA20; ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FA20U)));
    return target(self, p0, p1);
}

// RVA 0x2FB40; ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_InlineIsEqualUnknown(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FB40U)));
    return target(self, p0);
}

// RVA 0x2FB70; ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlInternalQueryInterface(void* self, void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FB70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2FCE0; ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FCE0U)));
    return target(self, p0, p1);
}

// RVA 0x2FFA0; ?WaitForVBlank@CDXGIOutput@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FFA0U)));
    return target(self);
}

// RVA 0x300F0; ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x300F0U)));
    return target(self, p0);
}

// RVA 0x304E0; ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsYUVSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x304E0U)));
    return target(self);
}

// RVA 0x30534; ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline bool global_isfinitematrix(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30534U)));
    return target(p0);
}

// RVA 0x305F0; ?Release@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x305F0U)));
    return target(self);
}

// RVA 0x30650; ?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30650U)));
    return target(self);
}

// RVA 0x30800; ?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30800U)));
    return target(self);
}

// RVA 0x30800; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30800U)));
    return target(self);
}

// RVA 0x30830; ?Delete@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30830U)));
    target(p0);
}

// RVA 0x30830; ?Delete@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30830U)));
    target(p0);
}

// RVA 0x30860; ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30860U)));
    return target(self, p0, p1);
}

// RVA 0x309C0; ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ; PDB internal.
inline void ObjectLock_Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x309C0U)));
    target(self);
}

// RVA 0x30A00; ?AddRef@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30A00U)));
    return target(self);
}

// RVA 0x30A60; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30A60U)));
    return target(p0, p1);
}

// RVA 0x30AD0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30AD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x30C80; ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30C80U)));
    return target(self, p0, p1);
}

// RVA 0x30E30; ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z; PDB internal.
inline void CDXGISwapChain_ConvertToKMT(const void* p0, void* p1) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30E30U)));
    target(p0, p1);
}

// RVA 0x31330; ?CheckFlipRedirected@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_CheckFlipRedirected(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31330U)));
    target(self);
}

// RVA 0x31490; ?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31490U)));
    return target(self);
}

// RVA 0x314D0; ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_SetPreviousBackBufferInitialized(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x314D0U)));
    target(self, p0);
}

// RVA 0x317D0; ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChain(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x317D0U)));
    return target(self, p0);
}

// RVA 0x3181C; ?Attach@?$CComPtrBase@VCDXGISwapChain@@@ATL@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CComPtrBase_class_CDXGISwapChain__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3181CU)));
    target(self, p0);
}

// RVA 0x31860; ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31860U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x31D30; ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJPEAUIDXGIDeviceInternal3@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH22@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31D30U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x326E0; ?ShouldActivateGraphicsPerformanceMonitor@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_ShouldActivateGraphicsPerformanceMonitor(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x326E0U)));
    return target(self);
}

// RVA 0x32720; ?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32720U)));
    return target(self);
}

// RVA 0x32790; ?IsCurrent@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32790U)));
    return target(self);
}

// RVA 0x32830; ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_ConvertInvalidPresentCountToZero(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32830U)));
    return target(self, p0);
}

// RVA 0x32B20; ?IsWindowedSwapEffectUpgradeRequired@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsWindowedSwapEffectUpgradeRequired(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32B20U)));
    return target(self);
}

// RVA 0x333D8; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333D8U)));
    return target();
}

// RVA 0x3447C; ?InitWindowedSwapEffectUpgrade@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitWindowedSwapEffectUpgrade(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3447CU)));
    target(self);
}

// RVA 0x34798; ?InitBufferUpgradeEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBufferUpgradeEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34798U)));
    target(self);
}

// RVA 0x34954; ?HasAnyHdrOutput@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_HasAnyHdrOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34954U)));
    return target(self);
}

// RVA 0x34998; ?EvaluateBufferUpgradeEligibility@CModule@@QEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool CModule_EvaluateBufferUpgradeEligibility(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34998U)));
    return target(self, p0);
}

// RVA 0x34AC8; ?WindowedSwapEffectUpgradePerAppDisabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_WindowedSwapEffectUpgradePerAppDisabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34AC8U)));
    return target(self);
}

// RVA 0x35550; ?IsBufferUpgradeEligible@CDXGISwapChain@@QEBA_N_N0@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBufferUpgradeEligible(const void* self, bool p0, bool p1) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35550U)));
    return target(self, p0, p1);
}

// RVA 0x38930; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38930U)));
    target(p0, p1, p2);
}

// RVA 0x389D0; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389D0U)));
    target(p0);
}

// RVA 0x38A00; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38A00U)));
    target(p0);
}

// RVA 0x38B50; ?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B50U)));
    return target(self, p0);
}

// RVA 0x38BB8; ?InitializeSwapChainCreationStateFullScreen@CDXGISwapChain@@QEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitializeSwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BB8U)));
    return target(self, p0);
}

// RVA 0x39320; ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39320U)));
    return target(self, p0, p1);
}

// RVA 0x39530; ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39530U)));
    return target(self, p0, p1);
}

// RVA 0x3A270; ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A270U)));
    return target(self);
}

// RVA 0x3A2F0; ?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A2F0U)));
    return target(self);
}

// RVA 0x3A360; ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A360U)));
    return target(self, p0);
}

// RVA 0x3A4D0; ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A4D0U)));
    return target(self, p0);
}

// RVA 0x3A500; ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A500U)));
    return target(self, p0);
}

// RVA 0x3A540; ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A540U)));
    return target(self, p0);
}

// RVA 0x3B420; ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B420U)));
    return target(self, p0, p1);
}

// RVA 0x3B45C; ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutputInternal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, bool p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B45CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3B6F8; ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_Initialize(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, const void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B6F8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3BE30; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____c12d58ec801f6efd(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BE30U)));
    return target(p0);
}

// RVA 0x3BE60; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-1073741811___class_Valid_-1073741130__8dae85e85c45a28e(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BE60U)));
    return target(p0);
}

// RVA 0x3BEB8; ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEB8U)));
    return target(p0);
}

// RVA 0x3C0B4; ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithQDC(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C0B4U)));
    target(self, p0, p1);
}

// RVA 0x3C4D4; ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromRemoteDesktop(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C4D4U)));
    target(self, p0, p1);
}

// RVA 0x3C5E8; ?LogSwapChainCreationEvent@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_LogSwapChainCreationEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C5E8U)));
    target(self);
}

// RVA 0x3C8E0; ?GetCASOTelemetry@CDXGISwapChain@@QEBAXPEAW4HYBRID_DFLIP_MODE@@PEAHPEAIPEAW4CASO_FALLBACK_REASON@@@Z; PDB internal.
inline void CDXGISwapChain_GetCASOTelemetry(const void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C8E0U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x3C990; ?GetAdapterDescByLuid@CDXGIFactory@@QEBAPEBUSAdapterDesc@@AEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline const void* CDXGIFactory_GetAdapterDescByLuid(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C990U)));
    return target(self, p0);
}

// RVA 0x3CA48; ?IsCrossAdapterScanOutEligible@CDXGISwapChain@@QEBA_NPEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCrossAdapterScanOutEligible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA48U)));
    return target(self, p0);
}

// RVA 0x3CA80; ?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA80U)));
    return target(self, p0);
}

// RVA 0x3CAA0; ?IsVariableRefreshRateOverrideEligible@CDXGISwapChain@@IEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsVariableRefreshRateOverrideEligible(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CAA0U)));
    return target(self, p0);
}

// RVA 0x3CAD0; ?IsOutputVariableRefreshRate@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsOutputVariableRefreshRate(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CAD0U)));
    return target(self);
}

// RVA 0x3CB30; ?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB30U)));
    return target(self, p0);
}

// RVA 0x3CB50; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB50U)));
    target(self);
}

// RVA 0x3CB70; ?CreateWindowedProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB70U)));
    target(self, p0);
}

// RVA 0x3CFC8; ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetPrimaryDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CFC8U)));
    target(self, p0);
}

// RVA 0x3D02C; ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGISwapChain_SetDecodeBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D02CU)));
    target(self, p0);
}

// RVA 0x3D12C; ?GetRequiredFlipModelUsage@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetRequiredFlipModelUsage(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D12CU)));
    return target(self);
}

// RVA 0x3D170; ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetBufferDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D170U)));
    target(self, p0);
}

// RVA 0x3D1C4; ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1C4U)));
    target(self, p0);
}

// RVA 0x3D1C4; ?AddUse@?$unique_usecntptr@UIDXGIResource@@@@AEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIResource__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1C4U)));
    target(self, p0);
}

// RVA 0x3D860; ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitCrossAdapterFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D860U)));
    return target(self, p0);
}

// RVA 0x3D968; ?GetCrossAdapterFenceFlags@CDXGISwapChain@@AEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCrossAdapterFenceFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D968U)));
    return target(self);
}

// RVA 0x3D9E4; ?CreateWindowedProxyWorker@CDXGISwapChain@@IEAAXPEBIIAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxyWorker(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D9E4U)));
    target(self, p0, p1, p2);
}

// RVA 0x3DC18; ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateProxyFlipHelper(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, void* p6, const void* p7, void* p8, bool p9, bool p10) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC18U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x3DFB4; ?DestroyWindowedProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyWindowedProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DFB4U)));
    target(self);
}

// RVA 0x3E0B4; ?ReleaseRedirectionSurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseRedirectionSurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E0B4U)));
    target(self);
}

// RVA 0x3E164; ??4?$unique_usecntptr@UIDXGIResource@@@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* unique_usecntptr_struct_IDXGIResource__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E164U)));
    return target(self, p0);
}

// RVA 0x3E1C0; ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIFenceInternal__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E1C0U)));
    target(self, p0);
}

// RVA 0x3E1C0; ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIResource__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E1C0U)));
    target(self, p0);
}

// RVA 0x3E260; ?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterAdaptersChangedEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E260U)));
    return target(self, p0, p1);
}

// RVA 0x3E2F0; ?Init@AdapterEnumModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t AdapterEnumModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E2F0U)));
    return target(self);
}

// RVA 0x3E570; ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E570U)));
    return target(self, p0, p1);
}

// RVA 0x3E71C; ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HardwareContentProtectionTeardownModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E71CU)));
    return target(self);
}

// RVA 0x3E7E0; ?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_UnregisterAdaptersChangedEvent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E7E0U)));
    return target(self, p0);
}

// RVA 0x3E850; ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E850U)));
    target(self, p0);
}

// RVA 0x3E8C0; ?Unregister@NotificationRegistry@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_Unregister(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E8C0U)));
    return target(self, p0);
}

// RVA 0x3E920; ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E920U)));
    return target(self, p0, p1);
}

// RVA 0x3EA10; ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLazyModule_InsertSwapChain(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA10U)));
    return target(self, p0);
}

// RVA 0x3EAE0; ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CLazyModule_BlitOcclusionWarn(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EAE0U)));
    target(self, p0);
}

// RVA 0x3EB2C; ?Init@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_Init(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB2CU)));
    target(self);
}

// RVA 0x3EBF4; ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterEvent(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3EDF8; ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CrossAdapterFence_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDF8U)));
    target(self);
}

// RVA 0x3EE6C; ?Close@SafeHANDLE@@QEAAXXZ; PDB internal.
inline void SafeHANDLE_Close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE6CU)));
    target(self);
}

// RVA 0x3EE9C; ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE9CU)));
    target(self, p0);
}

// RVA 0x3EF3C; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EF3CU)));
    target(self);
}

// RVA 0x3EFBC; ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_NAEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_InsertNotificationRecord(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EFBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F154; ?Dupe@NotificationRecord@NotificationRegistry@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Dupe(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F154U)));
    return target(self);
}

// RVA 0x3F30C; ?UpdateWindowedSwapEffectUpgrade@CModule@@QEAAXPEAUHWND__@@@Z; PDB internal.
inline void CModule_UpdateWindowedSwapEffectUpgrade(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F30CU)));
    target(self, p0);
}

// RVA 0x3F420; ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_DllMainInt(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F420U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F980; ?Register@CDXGITelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGITelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F980U)));
    return target(self);
}

// RVA 0x3F9B0; ?Register@CTelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F9B0U)));
    return target(self);
}

// RVA 0x3FB18; ?DeInit@AdapterEnumModuleData@@QEAAXXZ; PDB internal.
inline void AdapterEnumModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB18U)));
    target(self);
}

// RVA 0x3FC54; ?DeInit@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC54U)));
    target(self);
}

// RVA 0x3FDBC; ?ClearAllDetours@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearAllDetours(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FDBCU)));
    return target(self);
}

// RVA 0x40400; ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ; PDB internal.
inline void CDXGIMutexInSeparateThread_DestroyMutex(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40400U)));
    target(self);
}

// RVA 0x40438; ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareIndirectPresent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40438U)));
    return target(self, p0);
}

// RVA 0x405A4; ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetupIndirectSwapChain(void* self, std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x405A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4092C; ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4092CU)));
    return target(self, p0, p1);
}

// RVA 0x40B78; ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B78U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40C20; ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_TransitionBackBuffer0ForProtection(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C20U)));
    return target(self);
}

// RVA 0x40F44; ?FinalRelease@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F44U)));
    target(self);
}

// RVA 0x41118; ?RemoveObjectFromDebug@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@IEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__RemoveObjectFromDebug(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41118U)));
    target(self);
}

// RVA 0x411DC; ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIBaseAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x411DCU)));
    target(self);
}

// RVA 0x413B4; ?Destroy@CDestructionNotifier@@QEAAXXZ; PDB internal.
inline void CDestructionNotifier_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x413B4U)));
    target(self);
}

// RVA 0x41474; ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_RecreateWindowedBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41474U)));
    target(self);
}

// RVA 0x4191C; ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyPrimarySurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4191CU)));
    target(self);
}

// RVA 0x4196C; ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_DestroyOwnedBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4196CU)));
    target(p0);
}

// RVA 0x419D0; ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z; PDB internal.
inline void CDXGISwapChainWrapper_Blt(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x419D0U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x41AFC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147467263____57990cea927f39d4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41AFCU)));
    return target(p0);
}

// RVA 0x41B50; ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B50U)));
    target(self);
}

// RVA 0x41B6C; ?UseHybridCrossAdapterDirectFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseHybridCrossAdapterDirectFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B6CU)));
    return target(self);
}

// RVA 0x41B94; ?GetOutputWindowForBind@CDXGISwapChain@@QEBAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetOutputWindowForBind(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B94U)));
    return target(self);
}

// RVA 0x41BD0; ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41BD0U)));
    return target(self);
}

// RVA 0x41C00; ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C00U)));
    return target(self);
}

// RVA 0x41C30; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C30U)));
    target(self);
}

// RVA 0x41C30; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C30U)));
    target(self);
}

// RVA 0x41C50; ?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C50U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x41CD0; ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41CD0U)));
    return target(self, p0);
}

// RVA 0x4494C; ?SetHybridCrossAdapterFlip@CDXGISwapChain@@AEAAJ_NAEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHybridCrossAdapterFlip(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4494CU)));
    return target(self, p0, p1);
}

// RVA 0x44CCC; ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComPtrAssign(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44CCCU)));
    return target(self, p0, p1);
}

// RVA 0x44D30; ?TakeLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D30U)));
    target(self);
}

// RVA 0x44E04; ?RemoveFactory@CModule@@QEAAXPEAVCDXGIFactory@@AEA_N@Z; PDB internal.
inline void CModule_RemoveFactory(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44E04U)));
    target(self, p0, p1);
}

// RVA 0x4510C; ?CheckPowerState@CDXGIOutput@@QEAAJPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckPowerState(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4510CU)));
    return target(self, p0);
}

// RVA 0x45210; ?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45210U)));
    return target(self);
}

// RVA 0x454A0; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x454A0U)));
    return target(self, p0);
}

// RVA 0x45FD0; ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45FD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x46170; ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46170U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x4629C; ?_InternalQueryInterface@CD3D12Resource@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4629CU)));
    return target(self, p0, p1);
}

// RVA 0x464B0; ?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x464B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x46704; ?FinalRelease@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46704U)));
    target(self);
}

// RVA 0x46870; ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46870U)));
    return target(self, p0, p1);
}

// RVA 0x4ABB8; ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyFlipBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ABB8U)));
    return target(self);
}

// RVA 0x4AC24; ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowTransparent(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AC24U)));
    return target(p0, p1);
}

// RVA 0x4AD1C; ?IsWindowCloaked@@YAHPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowCloaked(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AD1CU)));
    return target(p0);
}

// RVA 0x4AD84; ?PrepareWindowedBltCrossAdapterSurface@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareWindowedBltCrossAdapterSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AD84U)));
    return target(self);
}

// RVA 0x4B060; ?ProxyBuffer@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyBuffer(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B060U)));
    return target(self);
}

// RVA 0x4BA9C; ?IsSoftware@SAdapterDesc@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool SAdapterDesc_IsSoftware(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA9CU)));
    return target(self);
}

// RVA 0x4BAC4; ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z; PDB internal.
inline void global_ReparentOutputs(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAC4U)));
    target(p0, p1);
}

// RVA 0x4C0B0; ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C0B0U)));
    return target(self, p0);
}

// RVA 0x4C120; ?GetDescImpl@CDXGIOutput@@AEAAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDescImpl(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C120U)));
    return target(self, p0, p1);
}

// RVA 0x4C280; ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C280U)));
    return target(self);
}

// RVA 0x4C2F4; ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_TransformDirtyRegions(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F4U)));
    target(self, p0, p1);
}

// RVA 0x4C450; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C450U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C5A4; ?Retrieve@CPrivateData@@QEBAXPEAX@Z; PDB internal.
inline void CPrivateData_Retrieve(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C5A4U)));
    target(self, p0);
}

// RVA 0x4C600; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C600U)));
    return target();
}

// RVA 0x4C610; ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C610U)));
    return target(self, p0);
}

// RVA 0x4C6E0; ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C6E0U)));
    return target(self, p0, p1);
}

// RVA 0x4CAE0; ?IsMultiSession0@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsMultiSession0() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CAE0U)));
    return target();
}

// RVA 0x4CCC8; ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z; PDB internal.
inline void CDXGISwapChain_MakeWindowAssociation(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CCC8U)));
    target(self, p0);
}

// RVA 0x4CDB4; ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdatePrintScreenHandling(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CDB4U)));
    target(self);
}

// RVA 0x4CEE0; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CEE0U)));
    return target();
}

// RVA 0x4CEF0; ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CEF0U)));
    target(self, p0);
}

// RVA 0x4CF60; ?InsertImplicitSync@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF60U)));
    return target(self);
}

// RVA 0x4D100; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D2A4; ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CDXGIAdapter_RemoveOutput(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D2A4U)));
    target(self, p0);
}

// RVA 0x4D380; ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D380U)));
    return target(self);
}

// RVA 0x4D5C0; ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_2__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D5C0U)));
    return target(self, p0, p1);
}

// RVA 0x4D660; ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D660U)));
    target(self, p0);
}

// RVA 0x4D6D0; ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6D0U)));
    return target(self);
}

// RVA 0x4D750; ?_GetEntries@CDXGISwapChain@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGISwapChain__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D750U)));
    return target();
}

// RVA 0x4D760; ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D760U)));
    return target(self);
}

// RVA 0x4D86C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0IABOAAAA@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____1533040e122aba39(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D86CU)));
    return target(p0);
}

// RVA 0x4D8C0; ?ReleaseLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8C0U)));
    target(self);
}

// RVA 0x4D8D8; ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z; PDB internal.
inline void CDXGISwapChain_GetFullscreenStateNonInvasive(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8D8U)));
    target(self, p0);
}

// RVA 0x4D910; ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D910U)));
    return target(self);
}

// RVA 0x4D9F0; ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D9F0U)));
    return target(self);
}

// RVA 0x4DA14; ?NumOutputs@CDXGIAdapter@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIAdapter_NumOutputs(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA14U)));
    return target(self, p0);
}

// RVA 0x4DACC; ?ETWWrite@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DACCU)));
    target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3A0; ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self);
}

// RVA 0x4E3B4; ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDWMPlane(const void* self, std::uint32_t p0) {
    using Fn = bool (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3B4U)));
    return target(self, p0);
}

// RVA 0x4E3E0; ?TakeLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3E0U)));
    target(self);
}

// RVA 0x4E3F8; ??4?$CComPtr@UID3D12Fence@@@ATL@@QEAAPEAUID3D12Fence@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12Fence__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3F8U)));
    return target(self, p0);
}

// RVA 0x4E520; ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E520U)));
    return target(self, p0, p1);
}

// RVA 0x4E710; ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E710U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E7E0; ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationModeImpl(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E7E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4EB98; ?AcquireBufferDecode@CDXGISwapChain@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBufferDecode(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB98U)));
    return target(self, p0);
}

// RVA 0x4EC2C; ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurfaceInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC2CU)));
    return target(self, p0);
}

// RVA 0x4EF50; ?RecordHRESULTAlways@@YAXJPEBD0H@Z; PDB internal.
inline void global_RecordHRESULTAlways(std::int32_t p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(std::int32_t, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EF50U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4EF50; ?RecordJournal@@YAXIPEBD_N@Z; PDB internal.
inline void global_RecordJournal(std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EF50U)));
    target(p0, p1, p2);
}

// RVA 0x4EF60; ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EF60U)));
    return target(self);
}

// RVA 0x4EFA0; ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EFA0U)));
    return target(self, p0, p1);
}

// RVA 0x4F030; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F030U)));
    target(self);
}

// RVA 0x4F04C; ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CModule_InsertFactory(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F04CU)));
    target(self, p0);
}

// RVA 0x4F140; ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ; PDB internal.
inline void CModule_QueryMaximizedWindowedFullscreen(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F140U)));
    target(self);
}

// RVA 0x4F540; ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F540U)));
    return target(self, p0, p1);
}

// RVA 0x4F5D0; ?Lock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5D0U)));
    return target(self);
}

// RVA 0x4F5F0; ?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4FCE0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_fc736d87955f122b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FCE0U)));
    return target(self);
}

// RVA 0x4FD14; ?RecordHRESULT@@YAJJPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULT(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD14U)));
    return target(p0, p1);
}

// RVA 0x4FDA0; ?Convert@CHDRConverterDx11@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50080; ?Render@CRenderPassQuad@RenderPassDx11@@QEAAJPEAUID3D11DeviceContext1@@PEAUID3D11Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50080U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50A6C; ?SetupRenderState@CRenderPassQuad@RenderPassDx11@@AEAAJPEAUID3D11DeviceContext1@@IIPEAPEAUID3DDeviceContextState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_SetupRenderState(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50A6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x50D90; ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_ClearAdapters(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D90U)));
    target(self, p0);
}

// RVA 0x50F58; ?FinalRelease@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F58U)));
    target(self);
}

// RVA 0x51280; ?Unlock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51280U)));
    return target(self);
}

// RVA 0x512D0; ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x512D0U)));
    target(self, p0);
}

// RVA 0x51300; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51300; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51300; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51300; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51300; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51420; ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void UniqueHMODULE_attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51420U)));
    target(self, p0);
}

// RVA 0x51650; ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51650U)));
    return target(self);
}

// RVA 0x51740; ?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51740U)));
    return target(self);
}

// RVA 0x51740; ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51740U)));
    return target(self);
}

// RVA 0x51740; ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51740U)));
    return target(self);
}

// RVA 0x51AF8; ?IsNonSequenceConsumer@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_IsNonSequenceConsumer(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51AF8U)));
    return target(self);
}

// RVA 0x51C00; ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51C00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51DD0; ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51E20; ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51FAC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____ddb42e2198b37b45(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51FACU)));
    return target(p0);
}

// RVA 0x52008; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_6ea7817d8b94e45e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52008U)));
    return target(self);
}

// RVA 0x52058; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____40043acae454ffa0(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52058U)));
    return target(p0);
}

// RVA 0x520B0; ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x520B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52278; ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComQIPtrAssign(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52278U)));
    return target(self, p0, p1, p2);
}

// RVA 0x522E0; ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl2(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x522E0U)));
    return target(p0, p1, p2);
}

// RVA 0x52404; ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IUnknown__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52404U)));
    return target(self, p0);
}

// RVA 0x52494; ?LogDXGI2FactoryCreateAttempt@CDXGITelemetryHelper@@QEAAXI@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDXGI2FactoryCreateAttempt(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52494U)));
    target(self, p0);
}

// RVA 0x526A4; ?PrepareInfoForTelemetry@EnumAdapterByGpuPreferenceInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t EnumAdapterByGpuPreferenceInfo_PrepareInfoForTelemetry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x526A4U)));
    return target(self);
}

// RVA 0x52874; ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1_NP6AX2KPEAX@Z3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRegistryWatcher_SetDWORDWatch(void* self, void* p0, const void* p1, const void* p2, bool p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52874U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x52954; ?Cleanup@CRegistryWatcher@@AEAAXXZ; PDB internal.
inline void CRegistryWatcher_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52954U)));
    target(self);
}

// RVA 0x529D0; ?MarkPresent@CD3D12Device@@QEAAXPEBUDXGI_PRESENTSURFACE@@IPEBU_D3DKMT_PRESENT@@@Z; PDB internal.
inline void CD3D12Device_MarkPresent(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529D0U)));
    target(self, p0, p1, p2);
}

// RVA 0x52A50; ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_3__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A50U)));
    return target(self, p0, p1);
}

// RVA 0x52AE4; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52AE4U)));
    target(self);
}

// RVA 0x52CB0; ?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52CB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53160; ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53160U)));
    return target(self, p0, p1);
}

// RVA 0x531A0; ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x531A0U)));
    return target(self, p0);
}

// RVA 0x532F0; ?AtlWinModuleTerm@ATL@@YAJPEAU_ATL_WIN_MODULE70@1@PEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlWinModuleTerm(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x532F0U)));
    return target(self, p0, p1);
}

// RVA 0x533B8; ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short____RemoveAll(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x533B8U)));
    target(self);
}

// RVA 0x53750; ??$EqualDMF@$01@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_2(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53750U)));
    return target(p0, p1);
}

// RVA 0x537A0; ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x537A0U)));
    return target(self, p0, p1);
}

// RVA 0x53860; ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckHardwareCompositionSupport(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53860U)));
    return target(self, p0);
}

// RVA 0x539AC; ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z; PDB internal.
inline void CD3D12Device_AdjustPresentLimitSemaphore(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x539ACU)));
    target(self, p0);
}

// RVA 0x53A40; ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CD3D12Device_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A40U)));
    return target(self);
}

// RVA 0x53B20; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53B20U)));
    return target();
}

// RVA 0x53B90; ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53B90U)));
    return target(self, p0, p1);
}

// RVA 0x540A0; ?Convert@CHDRConverterDx12@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x540A0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x542E8; ?Render@CRenderPassQuad@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@PEAUID3D12Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render_2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542E8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54814; ?EnsureRenderResourceForNode@CRenderPassQuad@RenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54814U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x54960; ?WaitForFence@WaitableFence@RenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitForFence(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54960U)));
    return target(self);
}

// RVA 0x549E8; ?SignalFence@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x549E8U)));
    return target(self, p0);
}

// RVA 0x54A44; ?DetermineNodeIndexFromCommandQueue@@YAIPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DetermineNodeIndexFromCommandQueue(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A44U)));
    return target(p0, p1);
}

// RVA 0x54ABC; ?EnsureShaderResourceForNode@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_EnsureShaderResourceForNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54ABCU)));
    return target(self, p0);
}

// RVA 0x54FF0; ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54FF0U)));
    return target(self, p0, p1);
}

// RVA 0x553A0; ?IsWARPOrRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsWARPOrRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x553A0U)));
    return target(p0);
}

// RVA 0x55424; ?IsRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55424U)));
    return target(p0);
}

// RVA 0x55710; ?FinalRelease@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55710U)));
    target(self);
}

// RVA 0x55DF0; ?Release@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55DF0U)));
    return target(self);
}

// RVA 0x55E50; ?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E50U)));
    return target(self, p0);
}

// RVA 0x55E90; ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E90U)));
    return target(self);
}

// RVA 0x55F30; ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55F30U)));
    return target(self);
}

// RVA 0x56010; ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_SwapChainDeath(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56010U)));
    target(p0, p1);
}

// RVA 0x56188; ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetHudSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56188U)));
    target(self, p0);
}

// RVA 0x56220; ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_0__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56220U)));
    return target(self, p0, p1);
}

// RVA 0x56240; ?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56240U)));
    return target(self);
}

// RVA 0x565C0; ?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x565C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x56620; ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56620U)));
    return target(self);
}

// RVA 0x56640; ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56640U)));
    return target(self, p0, p1);
}

// RVA 0x567D0; ?LOEnter@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567D0U)));
    target(self);
}

// RVA 0x567F0; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567F0U)));
    return target();
}

// RVA 0x567F0; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567F0U)));
    return target();
}

// RVA 0x56800; ?QueryInterfaceTest@@YA_NPEAUIUnknown@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_QueryInterfaceTest(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56800U)));
    return target(p0, p1);
}

// RVA 0x56850; ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56850U)));
    return target(self);
}

// RVA 0x56890; ??$EqualDMF@$0A@@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_0(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56890U)));
    return target(p0, p1);
}

// RVA 0x568A4; ?DestroyFullscreenProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFullscreenProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x568A4U)));
    target(self);
}

// RVA 0x56A18; ??$BinaryCompatValue@$0BP@@@YA_NAEAY0BP@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_31(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A18U)));
    return target(p0, p1, p2);
}

// RVA 0x56A40; ?LOLeave@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A40U)));
    target(self);
}

// RVA 0x56C60; ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGILightweightDevice_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56C60U)));
    return target(self);
}

// RVA 0x56C9C; ?IsHDREnabled@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHDREnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56C9CU)));
    return target(self);
}

// RVA 0x56CF0; ?Execute@CHDRConverter@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56CF0U)));
    return target(self, p0);
}

// RVA 0x56DC0; ?ExecuteInternal@CHDRConverter@@AEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_ExecuteInternal(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56DC0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x56E48; ?QueryDxgGameConfigStoreGPropHonorFSEWinCompat@@YA_NPEAUIGameConfigStore@ExecutionModel@@_N@Z; PDB internal.
[[nodiscard]] inline bool global_QueryDxgGameConfigStoreGPropHonorFSEWinCompat(void* p0, bool p1) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56E48U)));
    return target(p0, p1);
}

// RVA 0x56F80; ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56F80U)));
    return target(self, p0);
}

// RVA 0x57090; ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57090U)));
    return target(self, p0, p1);
}

// RVA 0x570A0; ??$BinaryCompatValue@$0BE@@@YA_NAEAY0BE@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_20(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x570A0U)));
    return target(p0, p1, p2);
}

// RVA 0x570A0; ??$BinaryCompatValue@$0BG@@@YA_NAEAY0BG@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_22(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x570A0U)));
    return target(p0, p1, p2);
}

// RVA 0x570A0; ??$BinaryCompatValue@$0BN@@@YA_NAEAY0BN@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_29(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x570A0U)));
    return target(p0, p1, p2);
}

// RVA 0x576A0; ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x576A0U)));
    return target(self);
}

// RVA 0x57870; ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57870U)));
    return target(self, p0);
}

// RVA 0x57AA4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270490___cla_0e0fdaddf8857b5d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57AA4U)));
    return target(self);
}

// RVA 0x57AE0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_2fb030a0edf33b70(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57AE0U)));
    return target(self);
}

// RVA 0x57B14; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024809___class_Valid_-2147024882__781f32c94730e2ae(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B14U)));
    return target(p0);
}

// RVA 0x57B74; ??$BinaryCompatValue@$0BF@@@YA_NAEAY0BF@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_21(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B74U)));
    return target(p0, p1, p2);
}

// RVA 0x57B74; ??$BinaryCompatValue@$0BK@@@YA_NAEAY0BK@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_26(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B74U)));
    return target(p0, p1, p2);
}

// RVA 0x57BA0; ??$EqualDMF@$02@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_3(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57BA0U)));
    return target(p0, p1);
}

// RVA 0x57BC0; ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57BC0U)));
    return target(self, p0);
}

// RVA 0x57ED0; ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57ED0U)));
    return target(self, p0);
}

// RVA 0x57F80; ??_FAutoHRGN@@QEAAXXZ; PDB internal.
inline void AutoHRGN__default_constructor_closure(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57F80U)));
    target(self);
}

// RVA 0x57FA0; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAADG@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____cb652424fed95427(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57FA0U)));
    return target(p0);
}

// RVA 0x58020; ?Init@StereoModuleData@@QEAAXPEA_N0@Z; PDB internal.
inline void StereoModuleData_Init(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58020U)));
    target(self, p0, p1);
}

// RVA 0x58170; ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58170U)));
    return target(self);
}

// RVA 0x582F8; ?GetStereoConfigDefaultValue@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetStereoConfigDefaultValue() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x582F8U)));
    return target();
}

// RVA 0x58760; ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58760U)));
    return target(self, p0);
}

// RVA 0x58E50; ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58E50U)));
    return target(self);
}

// RVA 0x58E50; ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58E50U)));
    return target(self);
}

// RVA 0x58EB0; ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58EB0U)));
    return target(self, p0);
}

// RVA 0x58F90; ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_1__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58F90U)));
    return target(self, p0, p1);
}

// RVA 0x59060; ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EscapeCB(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59060U)));
    return target(p0, p1);
}

// RVA 0x590E0; ?CreateCompositionSurface@CDXGISwapChain@@IEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x590E0U)));
    return target(self, p0);
}

// RVA 0x592C0; ??$EqualDMF@$00@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_1(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x592C0U)));
    return target(p0, p1);
}

// RVA 0x5AE18; ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AE18; ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AE18; ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AE18; ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AE18; ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AE18; ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AF30; ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AF30U)));
    return target(self);
}

// RVA 0x5AFB8; ?IsIFlipAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIFlipAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AFB8U)));
    return target(self);
}

// RVA 0x5B58C; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAD@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024882___class_Valid_-2005270523__d886f00ca470931a(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B58CU)));
    return target(p0);
}

// RVA 0x5B60C; ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreatePresentLimitSemaphore(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B60CU)));
    return target(p0);
}

// RVA 0x5B8F0; ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B8F0U)));
    return target(self);
}

// RVA 0x5B970; ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B970U)));
    return target(self, p0);
}

// RVA 0x5BB30; ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB30U)));
    return target(self, p0);
}

// RVA 0x5BCD0; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCD0U)));
    target(p0);
}

// RVA 0x5BCF0; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCF0U)));
    return target(self, p0);
}

// RVA 0x5BD40; ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DuplicateHandleSameAccess(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BD40U)));
    return target(p0, p1);
}

// RVA 0x5BDF0; ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BDF0U)));
    return target(self, p0, p1);
}

// RVA 0x5BDFC; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_0b8b0a5de3dac1c9(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BDFCU)));
    return target(self);
}

// RVA 0x5BE50; ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z; PDB internal.
inline void CDXGIBaseAdapter_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE50U)));
    target(self, p0);
}

// RVA 0x5BE60; ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z; PDB internal.
inline void CDXGIOutput_ReleaseOwnershipImpl(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE60U)));
    target(self, p0);
}

// RVA 0x5C0F8; ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z; PDB internal.
inline void CDXGIFactory_FindBasicRender(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C0F8U)));
    target(self, p0);
}

// RVA 0x5CBD0; ?UnRegister@CTelemetryHelper@@UEAAXXZ; PDB internal.
inline void CTelemetryHelper_UnRegister(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CBD0U)));
    target(self);
}

// RVA 0x5CEF0; ?CreateInstance@?$CComCreator@V?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@@ATL@@SAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCreator_class_ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy____CreateInstance(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CEF0U)));
    return target(p0, p1, p2);
}

// RVA 0x5D050; ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ; PDB internal.
inline void CDXGIOutput_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D050U)));
    target(self);
}

// RVA 0x5D09C; ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipHybridPrimary(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D09CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D4DC; ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4DCU)));
    target(self, p0, p1);
}

// RVA 0x5D570; ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z; PDB internal.
inline void CDXGIOutput_ForgetThisPrimary(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D570U)));
    target(p0, p1);
}

// RVA 0x5D690; ?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D690U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D7FC; ?GetConfigValueFromBuffer@@YAIPEBXK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetConfigValueFromBuffer(const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D7FCU)));
    return target(p0, p1);
}

// RVA 0x5D830; ?Release@?$CComPtrBase@UID3D12Device@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Device__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D830U)));
    target(self);
}

// RVA 0x5D860; ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeBuffers(void* self, std::uint32_t p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5DA34; ?UnbindFromDwm@CDXGISwapChain@@QEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_UnbindFromDwm(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA34U)));
    target(self, p0);
}

// RVA 0x5DC10; ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyBackBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DC10U)));
    target(self);
}

// RVA 0x5DDD0; ?AddRef@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDD0U)));
    return target(self);
}

// RVA 0x5DDD0; ?AddRef@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDD0U)));
    return target(self);
}

// RVA 0x5DDD0; ?AddRef@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDD0U)));
    return target(self);
}

// RVA 0x5DEE0; ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DEE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5DF84; ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedResource(void* self, std::int32_t p0, void* p1, void* p2, void* p3, bool p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF84U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5E0D4; ?IsRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E0D4U)));
    return target(self);
}

// RVA 0x5E180; ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E3F0; ?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E3F0U)));
    return target(self);
}

// RVA 0x5E480; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E480U)));
    return target();
}

// RVA 0x5E598; ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetStretchSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E598U)));
    target(self, p0);
}

// RVA 0x5E61C; ?IdempotentInitialze@GPMHelper@@QEAAXXZ; PDB internal.
inline void GPMHelper_IdempotentInitialze(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E61CU)));
    target(self);
}

// RVA 0x5E690; ?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E690U)));
    return target(self, p0);
}

// RVA 0x5E6B0; ?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6B0U)));
    return target(self);
}

// RVA 0x5E930; ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z; PDB internal.
inline void CDXGIOutputDuplication_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E930U)));
    target(self, p0);
}

// RVA 0x5E960; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E960U)));
    return target();
}

// RVA 0x5E970; ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E970U)));
    return target(self);
}

// RVA 0x5E970; ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E970U)));
    return target(self);
}

// RVA 0x5EB50; ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EB50U)));
    return target(self);
}

// RVA 0x5ECF8; ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ECF8U)));
    target(p0);
}

// RVA 0x5EE58; ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_InitThunks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE58U)));
    return target(self);
}

// RVA 0x5F0A0; ?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F0A0U)));
    return target(self, p0);
}

// RVA 0x5F224; ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterDriverVersionBlocked(const void* self, const void* p0, void* p1) {
    using Fn = bool (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F224U)));
    return target(self, p0, p1);
}

// RVA 0x5F3BC; ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_QueryBlockListDatabase(const void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = bool (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F3BCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F4F0; ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F4F0U)));
    return target(self, p0);
}

// RVA 0x5F520; ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F520U)));
    target(self);
}

// RVA 0x5F520; ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F520U)));
    target(self);
}

// RVA 0x5F540; ?HasDDAClient@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F540U)));
    return target(self);
}

// RVA 0x5F720; ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F720U)));
    return target(self);
}

// RVA 0x5F984; ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z; PDB internal.
[[nodiscard]] inline void* CComPtrEx_class_CDXGIOutput__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F984U)));
    return target(self, p0);
}

// RVA 0x5FA60; ?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA60U)));
    return target(self, p0);
}

// RVA 0x5FB30; ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FB40; ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB40U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBC8; ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z; PDB internal.
inline void CDXGISwapChain_BuildBackBufferPrimaryDescs(void* p0, void* p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBC8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FD50; ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z; PDB internal.
[[nodiscard]] inline bool global_operator(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FD50U)));
    return target(p0, p1);
}

// RVA 0x5FEC0; ?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FEC0U)));
    return target(self);
}

// RVA 0x5FF90; ?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF90U)));
    return target(self, p0, p1);
}

// RVA 0x6019C; ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ; PDB internal.
inline void ProxyWindow_DestroyProxyWindowImpl(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6019CU)));
    target(self);
}

// RVA 0x60220; ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60220U)));
    return target(self);
}

// RVA 0x60294; ?GetAdapterKernelHandle@CD3D12Device@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetAdapterKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60294U)));
    return target(self, p0);
}

// RVA 0x60570; ?GetBaseAdapter@CD3D12Device@@AEAAJAEAV?$CComPtr@UIDXGIAdapter@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetBaseAdapter(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60570U)));
    return target(self, p0);
}

// RVA 0x60620; ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60620U)));
    return target(self, p0);
}

// RVA 0x60694; ?Convert@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIResource@@0PEAUISwapChainEffect@@@Z; PDB internal.
inline void CDXGISwapChainWrapper_Convert(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60694U)));
    target(self, p0, p1, p2);
}

// RVA 0x60994; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAACA@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____e34753aa17f966ad(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60994U)));
    return target(p0);
}

// RVA 0x609E0; ?GetServiceInfo@GPMHelper@@AEAAJPEAUGPMServiceInfo@@PEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t GPMHelper_GetServiceInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x609E0U)));
    return target(self, p0, p1);
}

// RVA 0x60D08; ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void global_SetPrimarySurfacePrivateData(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D08U)));
    target(p0, p1, p2);
}

// RVA 0x60D70; ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z; PDB internal.
[[nodiscard]] inline bool global_ApplyHighDPIAwareShim(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D70U)));
    return target(p0);
}

// RVA 0x60F5C; ?IsFullscreenStyle@CDXGISwapChain@@IEAA_NJJ@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenStyle(void* self, std::int32_t p0, std::int32_t p1) {
    using Fn = bool (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60F5CU)));
    return target(self, p0, p1);
}

// RVA 0x60F80; ?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60F80U)));
    return target(self, p0);
}

// RVA 0x61058; ?GetEnabledMask@EffectsInfo@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t EffectsInfo_GetEnabledMask(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61058U)));
    return target(self);
}

// RVA 0x61080; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61080U)));
    target(p0, p1, p2);
}

// RVA 0x61090; ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ; PDB internal.
inline void CD3D12Device_DeviceCompletedHWNDFullscreenTransition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__c940b4182f8e7266(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ReleaseResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self, p0);
}

// RVA 0x61090; ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetTransitionalPrimaryResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self, p0);
}

// RVA 0x61090; ?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z; PDB internal.
inline void CD3D12Device_Unmap(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self, p0, p1);
}

// RVA 0x61090; ?Unmap@CSourceBitsDIBSection@@UEAAXXZ; PDB internal.
inline void CSourceBitsDIBSection_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self);
}

// RVA 0x61090; ?on_result@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEBUTipReportingInfo@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___cfffcd5e566e494e(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61090U)));
    target(self, p0);
}

// RVA 0x610AC; ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x610ACU)));
    return target(self);
}

// RVA 0x61200; ?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61200U)));
    return target(self, p0, p1);
}

// RVA 0x6141C; ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z; PDB internal.
[[nodiscard]] inline void* CModule_SDKLoadLibraryW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6141CU)));
    return target(self, p0);
}

// RVA 0x61654; ?TryTakeModeChangeLock@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_TryTakeModeChangeLock(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61654U)));
    return target(self);
}

// RVA 0x616C8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____db27d68395b9b9ed(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x616C8U)));
    return target(p0);
}

// RVA 0x61720; ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61720U)));
    return target(self, p0, p1);
}

// RVA 0x617C0; ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x617C0U)));
    return target(self, p0);
}

// RVA 0x61970; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_0a431dc0f710b3fa(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61970U)));
    return target(self);
}

// RVA 0x619C0; ?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x619C0U)));
    return target(self, p0, p1);
}

// RVA 0x619E0; ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x619E0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x61BC0; ?ChooseAndAddRefTargetOutput@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEAPEAV2@@Z; PDB internal.
inline void CDXGISwapChain_ChooseAndAddRefTargetOutput(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61BC0U)));
    target(self, p0, p1);
}

// RVA 0x61C40; ?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61C40U)));
    return target(self, p0, p1);
}

// RVA 0x61C60; ?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Fence_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61C60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61D00; ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_4(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D00U)));
    return target(p0);
}

// RVA 0x61D10; ?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D10U)));
    return target(self);
}

// RVA 0x61D50; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D50U)));
    return target(p0);
}

// RVA 0x61D50; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D50U)));
    return target(p0);
}

// RVA 0x62150; ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_4(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62150U)));
    target(p0, p1);
}

// RVA 0x62170; ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_1(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62170U)));
    target(p0, p1);
}

// RVA 0x62180; ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_3(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62180U)));
    target(p0, p1);
}

// RVA 0x62310; ?Release@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62310U)));
    return target(self);
}

// RVA 0x6233C; ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObjectRootEx_struct_ILockOwner__SafeAddUse(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6233CU)));
    return target(self);
}

// RVA 0x62380; ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62380U)));
    return target(self, p0, p1);
}

// RVA 0x6252C; ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeDwm(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6252CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x625F0; ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_3(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x625F0U)));
    return target(p0);
}

// RVA 0x62600; ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62600U)));
    return target(p0);
}

// RVA 0x62610; ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_0(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62610U)));
    target(p0, p1);
}

// RVA 0x62630; ?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62630U)));
    return target(self, p0);
}

// RVA 0x62C80; ?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C80U)));
    return target(self, p0);
}

// RVA 0x62C98; ?ETWRundown@CLazyModule@@QEAAXXZ; PDB internal.
inline void CLazyModule_ETWRundown(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C98U)));
    target(self);
}

// RVA 0x630A0; ?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630A0U)));
    return target(self);
}

// RVA 0x630B0; ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z; PDB internal.
inline void CDXGIOutput_GetMonitorRect(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630B0U)));
    target(self, p0);
}

// RVA 0x633A0; ?Delete@?$CUseCountedObject@VCD3D12Fence@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x633A0U)));
    target(p0);
}

// RVA 0x633A0; ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x633A0U)));
    target(p0);
}

// RVA 0x633A0; ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x633A0U)));
    target(self);
}

// RVA 0x633D0; ?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x633D0U)));
    return target(self, p0);
}

// RVA 0x633F0; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x633F0U)));
    target(p0);
}

// RVA 0x63450; ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_1(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63450U)));
    return target(p0);
}

// RVA 0x63760; ?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63760U)));
    return target(self);
}

// RVA 0x63770; ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_CreateProxyWindowImpl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63770U)));
    return target(self, p0);
}

// RVA 0x63A30; ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63A30U)));
    return target(self);
}

// RVA 0x63B8C; ?EvalAvailability@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_EvalAvailability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63B8CU)));
    target(self);
}

// RVA 0x63D10; ?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63D10U)));
    return target(self);
}

// RVA 0x63E20; ?GetRequiredIndirectDisplayUsage@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetRequiredIndirectDisplayUsage(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E20U)));
    return target(self);
}

// RVA 0x63F40; ?LOTryEnter@CLockOwner@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F40U)));
    return target(self);
}

// RVA 0x640D0; ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSubresourceSurface(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1);
}

// RVA 0x640D0; ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_GetContextResolver(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetCurrentResourceAndCommandQueue@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x640D0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrimaryDesc(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1);
}

// RVA 0x640D0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetSwapChainObject@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1);
}

// RVA 0x640D0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?InsertImplicitSync@SwapChainAssistant@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self);
}

// RVA 0x640D0; ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_Map(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x640D0; ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Map(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1);
}

// RVA 0x640D0; ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentMultiplaneOverlay(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x640D0; ?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_QueryScanoutCaps(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x640D0; ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetEvictionPriority(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetHardwareProtection(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0, p1);
}

// RVA 0x640D0; ?SetPassthrough@CHDRConverter@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetSwapChainInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self, p0);
}

// RVA 0x640D0; ?Unmap@CD3D12Resource@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Unmap(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640D0U)));
    return target(self);
}

// RVA 0x640E0; ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_EmulateScalingNone(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640E0U)));
    target(self, p0, p1, p2);
}

// RVA 0x64430; ?SupportsOverlays@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64430U)));
    return target(self);
}

// RVA 0x644C8; ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_TryCreateWatchdogThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x644C8U)));
    target(self);
}

// RVA 0x645C0; ?PreferPhysicallyContiguous@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_PreferPhysicallyContiguous(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645C0U)));
    return target(self);
}

// RVA 0x64634; ?InitializeDX12InterfaceSupport@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeDX12InterfaceSupport(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64634U)));
    target(self);
}

// RVA 0x647C0; ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_NodeIndexFromQueue(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x647C0U)));
    return target(p0);
}

// RVA 0x64814; ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64814U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x64814; ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64814U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x648E0; ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x648E0U)));
    return target(self);
}

// RVA 0x64944; ?InferBackbufferDimensions@CDXGISwapChain@@IEAAXPEAUHWND__@@PEAI1_N@Z; PDB internal.
inline void CDXGISwapChain_InferBackbufferDimensions(void* self, void* p0, void* p1, void* p2, bool p3) {
    using Fn = void (*)(void*, void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64944U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x64AB0; ?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ; PE export.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ; PE export.
[[nodiscard]] inline void* CDXGIAdapter_GetRdpAdapter(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ; PE export.
[[nodiscard]] inline void* CD3D12Resource_GetSharedHandleInternal(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?IsDCOutstanding@CD3D12Resource@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_IsDCOutstanding(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_IsMaximumFrameLatencyReached(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self, p0);
}

// RVA 0x64AB0; ?IsPassthrough@CHDRConverter@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__aea98294038cb379(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64AB0; ?PIXBeginCapture@@YAJIPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXBeginCapture(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(p0, p1);
}

// RVA 0x64AB0; ?PIXEndCapture@@YAJH@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXEndCapture(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(p0);
}

// RVA 0x64AB0; ?PIXGetCaptureState@@YAIXZ; PE export.
[[nodiscard]] inline std::uint32_t global_PIXGetCaptureState() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target();
}

// RVA 0x64AB0; ?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_RotateResourceIdentities(void* self, void* p0, const void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x64AB0; ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self);
}

// RVA 0x64F90; ?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F90U)));
    return target(self);
}

// RVA 0x64F90; ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainApplicationClass_GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F90U)));
    return target(self);
}

// RVA 0x65058; ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPrepWin32Sentinel_PrepUser(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65058U)));
    return target(self, p0, p1);
}

// RVA 0x652D0; ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652D0U)));
    return target(self, p0);
}

// RVA 0x65460; ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65460U)));
    return target(self, p0);
}

// RVA 0x654D0; ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x654D0U)));
    return target(self, p0);
}

// RVA 0x65A2C; ?ApplyModeChangeOnLaunch@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyModeChangeOnLaunch(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A2CU)));
    return target(self);
}

// RVA 0x65C64; ?InitPresentEffectsDeviceApplicability@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsDeviceApplicability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C64U)));
    target(self);
}

// RVA 0x65D2C; ?InitPresentEffectsEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D2CU)));
    target(self);
}

// RVA 0x66440; ?RestoreOriginalMode@CModule@@QEAAXXZ; PDB internal.
inline void CModule_RestoreOriginalMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66440U)));
    target(self);
}

// RVA 0x67030; ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67030U)));
    return target(self, p0, p1);
}

// RVA 0x67128; ?EnsureTextureTableSize@CDXGIIndirectSwapChain@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_EnsureTextureTableSize(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67128U)));
    return target(self, p0, p1);
}

// RVA 0x675AC; ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x675ACU)));
    target(self);
}

// RVA 0x6769C; ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FlushDevice(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6769CU)));
    target(self);
}

// RVA 0x67724; ?FreeTableSlot@CDXGIIndirectSwapChain@@AEAAXI@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FreeTableSlot(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67724U)));
    target(self, p0);
}

// RVA 0x678A0; ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Open(void* self, void* p0, std::uint32_t p1, std::int32_t p2, const void* p3, void* p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x678A0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x67CC0; ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67CC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x67F50; ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F50U)));
    return target(self, p0, p1);
}

// RVA 0x691F8; ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_RemoveGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x691F8U)));
    target(self, p0);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IActivationFactory__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IClosable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurface__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositionTarget@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositor@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositor__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositorController@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__ICompositorController__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerSta_aced801b7b8e406e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICompositorInterop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositorInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIContainerVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IContainerVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Core__ICoreWindow__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDesktopDevicePartner3__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDevice__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisualPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIInspectable@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IInspectable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIRestrictedErrorInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IRestrictedErrorInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UISpriteVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ISpriteVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69654; ?InternalRelease@?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisualCollection__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69654U)));
    return target(self);
}

// RVA 0x69684; ?IsWinComp@CLazyModule@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CLazyModule_IsWinComp(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69684U)));
    return target(self, p0);
}

// RVA 0x696D4; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x696D4U)));
    return target(self, p0);
}

// RVA 0x696D4; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x696D4U)));
    return target(self, p0);
}

// RVA 0x696D4; ??4?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAAPEAUID3D11Texture2D@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11Texture2D__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x696D4U)));
    return target(self, p0);
}

// RVA 0x696D4; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x696D4U)));
    return target(self, p0);
}

// RVA 0x69700; ?UCUseReleaseReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseReleaseReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69700U)));
    target(p0);
}

// RVA 0x69760; ?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69760U)));
    return target(self, p0, p1);
}

// RVA 0x69778; ?Cleanup@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69778U)));
    target(self);
}

// RVA 0x6989C; ??R?$unique_usecntptr_deleter@UID3D11DeviceContext5@@@@QEBAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11DeviceContext5__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6989CU)));
    target(self, p0);
}

// RVA 0x6989C; ??R?$unique_usecntptr_deleter@UID3D11Fence@@@@QEBAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11Fence__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6989CU)));
    target(self, p0);
}

// RVA 0x698FC; ?Reset@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x698FCU)));
    target(self);
}

// RVA 0x69964; ?WaitForIdle@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_WaitForIdle(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69964U)));
    target(self);
}

// RVA 0x6A1D0; ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1D0U)));
    return target(self, p0, p1);
}

// RVA 0x6A1F0; ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1F0U)));
    return target(self, p0);
}

// RVA 0x6A308; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_b2b4459938059ba8(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A308U)));
    return target(self);
}

// RVA 0x6A4B0; ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ; PDB internal.
inline void CDXGIOutputDuplication_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A4B0U)));
    target(self);
}

// RVA 0x6A638; ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_ReleaseUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A638U)));
    target(p0);
}

// RVA 0x6A714; ?WaitForLinkConfigDone@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForLinkConfigDone(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A714U)));
    return target(self);
}

// RVA 0x6A8E0; ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_89(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A8E0U)));
    target(p0, p1);
}

// RVA 0x6AB20; ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_87(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB20U)));
    target(p0, p1);
}

// RVA 0x6AB20; ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_88(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB20U)));
    target(p0, p1);
}

// RVA 0x6AB20; ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_91(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB20U)));
    target(p0, p1);
}

// RVA 0x6ABC0; ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void TComObject_class_CD3D12Device__CreateInstance(const void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ABC0U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x6AC9C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_d8cb0cad72c45ec4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC9CU)));
    return target(self);
}

// RVA 0x6ADD4; ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N6@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9, bool p10, bool p11) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADD4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11);
}

// RVA 0x6B214; ?CheckHybridCrossAdapterScanOutSupported@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CheckHybridCrossAdapterScanOutSupported(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B214U)));
    target(self, p0);
}

// RVA 0x6B408; ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_AcquireExclusiveModeMutex(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B408U)));
    return target(self);
}

// RVA 0x6B9A0; ?CreateWindowedIntermediateProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_CreateWindowedIntermediateProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B9A0U)));
    target(self);
}

// RVA 0x6BE7C; ?ReportJournal@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReportJournal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE7CU)));
    target(self);
}

// RVA 0x6BF4C; ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z; PDB internal.
inline void CDXGIOutput_FindClosestMatchingModeValidate(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BF4CU)));
    target(self, p0, p1);
}

// RVA 0x6C240; ?UCUseAddReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseAddReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C240U)));
    target(p0);
}

// RVA 0x6C4C8; ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z; PDB internal.
[[nodiscard]] inline bool CDDI_PRIMARY_DESC_flip_compatible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C4C8U)));
    return target(self, p0);
}

// RVA 0x6C508; ?AcquireBufferNormal@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_AcquireBufferNormal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C508U)));
    target(self);
}

// RVA 0x6C774; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_3026ed4bea6135eb(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C774U)));
    return target(self);
}

// RVA 0x6C80C; ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C80CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x6C94C; ?ReturnCreatedFence@CD3D12Device@@AEAAJJPEAUID3D12Fence@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedFence(void* self, std::int32_t p0, void* p1, bool p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C94CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6CA6C; ?CheckDxgiDebugDll@@YAXXZ; PDB internal.
inline void global_CheckDxgiDebugDll() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA6CU)));
    target();
}

// RVA 0x6CB40; ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReleaseLastIndirectBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB40U)));
    return target(self, p0, p1);
}

// RVA 0x6CBE0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_ce0bc14b51966bb4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CBE0U)));
    return target(self);
}

// RVA 0x6CD58; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD58U)));
    target(self, p0);
}

// RVA 0x6CD9C; ?Attach@?$CComPtrBase@VCD3D12Device@@@ATL@@QEAAXPEAVCD3D12Device@@@Z; PDB internal.
inline void CComPtrBase_class_CD3D12Device__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD9CU)));
    target(self, p0);
}

// RVA 0x6CEC0; ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_IsValidWindowMessage(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CEC0U)));
    return target(self);
}

// RVA 0x6CFF0; ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CFF0U)));
    return target(self);
}

// RVA 0x6D048; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D048U)));
    return target(self, p0);
}

// RVA 0x6D080; ??$Sample@$0BM@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_28(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D080U)));
    target(p0, p1);
}

// RVA 0x6D080; ??$Sample@$0BN@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_29(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D080U)));
    target(p0, p1);
}

// RVA 0x6D0B0; ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D0B0U)));
    target(self);
}

// RVA 0x6D1B0; ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1B0U)));
    return target(self, p0, p1);
}

// RVA 0x6D1C8; ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetCurrentProxySurface(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1C8U)));
    return target(self);
}

// RVA 0x6D1F4; ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupportedImpl(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1F4U)));
    return target(self);
}

// RVA 0x6D220; ?ReleaseModeChangeLock@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReleaseModeChangeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D220U)));
    target(self);
}

// RVA 0x6D290; ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIOutput__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D290U)));
    return target();
}

// RVA 0x6D2B8; ?ResolutionExceedsLimit@DetourBehaviors@@QEAA_NII@Z; PDB internal.
[[nodiscard]] inline bool DetourBehaviors_ResolutionExceedsLimit(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D2B8U)));
    return target(self, p0, p1);
}

// RVA 0x6D340; ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12Device__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D340U)));
    return target(self, p0, p1);
}

// RVA 0x6ECF0; ?DetourLoadImageHlp@@YAPEAU_DETOUR_SYM_INFO@@XZ; PDB internal.
[[nodiscard]] inline void* global_DetourLoadImageHlp() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ECF0U)));
    return target();
}

// RVA 0x6F9F0; ?detour_gen_brk@@YAPEAEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* global_detour_gen_brk(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F9F0U)));
    return target(p0, p1);
}

// RVA 0x6FA40; ?detour_is_code_filler@@YAKPEAE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_detour_is_code_filler(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA40U)));
    return target(p0);
}

// RVA 0x70C90; ?CopyBytes@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytes(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70F10; ?CopyBytesPrefix@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesPrefix(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70F50; ?CopyBytesSegment@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesSegment(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70FA0; ?CopyBytesRax@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesRax(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70FA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70FF0; ?CopyBytesJump@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesJump(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71060; ?Invalid@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Invalid(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71060U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71070; ?Copy0F@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71070U)));
    return target(self, p0, p1, p2);
}

// RVA 0x710B0; ?Copy0F78@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F78(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x710B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x710F0; ?Copy66@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy66(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x710F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71130; ?Copy67@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy67(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71130U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71180; ?CopyF2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71180U)));
    return target(self, p0, p1, p2);
}

// RVA 0x711D0; ?CopyF3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x711D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71220; ?CopyF6@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF6(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71240; ?CopyF7@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF7(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71260; ?CopyFF@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyFF(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71260U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71300; ?CopyVex2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71300U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71330; ?CopyVex3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71330U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71380; ?CopyVexCommon@CDetourDis@@IEAAPEAEEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVexCommon(void* self, std::uint8_t p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, std::uint8_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x73EE0; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73EE0U)));
    target(p0, p1, p2);
}

// RVA 0x74C7C; ??Fatomic_ref_count@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t atomic_ref_count_operator--(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74C7CU)));
    return target(self);
}

// RVA 0x75140; ?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    target(self);
}

// RVA 0x75140; ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    target(self);
}

// RVA 0x75140; ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    target(self);
}

// RVA 0x75140; ?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    target(self);
}

// RVA 0x75140; ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    target(self);
}

// RVA 0x76A28; ?close@?$handle_type@Ubstr_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__bstr_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A28U)));
    target(self);
}

// RVA 0x76A50; ?close@?$handle_type@Uheap_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__heap_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A50U)));
    target(self);
}

// RVA 0x76A90; ?close@?$handle_type@Uhstring_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__hstring_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A90U)));
    target(self);
}

// RVA 0x76B4C; ?create_hstring_on_heap@impl@winrt@@YAPEAUhstring_header@12@PEBGI@Z; PDB internal.
[[nodiscard]] inline void* impl_create_hstring_on_heap(void* self, const void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B4CU)));
    return target(self, p0, p1);
}

// RVA 0x76D24; ?precreate_hstring_on_heap@impl@winrt@@YAPEAUshared_hstring_header@12@I@Z; PDB internal.
[[nodiscard]] inline void* impl_precreate_hstring_on_heap(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76D24U)));
    return target(self, p0);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIAgileObject@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileObject__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIAgileReference@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileReference__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIContextCallback@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IContextCallback__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UILanguageExceptionErrorInfo2@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__ILanguageExceptionErrorInfo2__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIMarshal@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IMarshal__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IRestrictedErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIActivationFactory@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IActivationF_e87fd08e6e1f177c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IUnknown__vo_0f4effcc872330b0(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x77024; ?unconditional_release_ref@IUnknown@Foundation@Windows@winrt@@AEAAXXZ; PDB internal.
inline void IUnknown_unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77024U)));
    target(self);
}

// RVA 0x7763C; ?Error@_com_error@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t com_error_Error(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7763CU)));
    return target(self);
}

// RVA 0x77650; ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77650U)));
    return target(self, p0, p1);
}

// RVA 0x77668; ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IDXGISurface__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77668U)));
    return target(self, p0);
}

// RVA 0x77700; ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77700U)));
    return target(self);
}

// RVA 0x777A8; ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777A8U)));
    target(self, p0);
}

// RVA 0x777E4; ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpEndSystemMemoryCreation(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777E4U)));
    target(self, p0, p1);
}

// RVA 0x77880; ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesCreate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77880U)));
    target(p0);
}

// RVA 0x77A40; ?DxSecurityAttributesRelease@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesRelease(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A40U)));
    target(p0);
}

// RVA 0x77AF0; ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIMutexInSeparateThread_InitMutex(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77AF0U)));
    return target(self, p0);
}

// RVA 0x77C6C; ?SetHandleIntegrityLevel@@YAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SetHandleIntegrityLevel(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C6CU)));
    return target(p0, p1);
}

// RVA 0x78394; ?ApplyDedicatedMemoryForUMA@@YAXPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
inline void global_ApplyDedicatedMemoryForUMA(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78394U)));
    target(p0);
}

// RVA 0x783EC; ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783ECU)));
    return target(p0);
}

// RVA 0x79510; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79510U)));
    return target(self, p0, p1);
}

// RVA 0x79510; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79510U)));
    return target(self, p0, p1);
}

// RVA 0x79530; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79530U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79624; ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsD3D10Level9(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79624U)));
    return target(p0);
}

// RVA 0x79650; ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79650U)));
    return target(self);
}

// RVA 0x79670; ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79670U)));
    return target(self, p0, p1);
}

// RVA 0x79730; ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79730U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79840; ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79840U)));
    return target(self);
}

// RVA 0x79E50; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79E6C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7A080; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPr_347095ab25a2345f(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A080U)));
    return target(self, p0, p1);
}

// RVA 0x7A110; ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A110U)));
    return target(self, p0);
}

// RVA 0x7A524; ?next@OutputEnumerator@@QEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* OutputEnumerator_next(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A524U)));
    return target(self);
}

// RVA 0x7A730; ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_2(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A730U)));
    target(p0, p1);
}

// RVA 0x7A740; ??$EqualDMF@$03@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_4(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A740U)));
    return target(p0, p1);
}

// RVA 0x7A770; ??$Sample@$09@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_10(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A770U)));
    target(p0, p1);
}

// RVA 0x7A820; ??$Sample@$0BI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_24(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A820U)));
    target(p0, p1);
}

// RVA 0x7A8A0; ??$Sample@$0FH@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_87(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A8A0U)));
    target(p0, p1);
}

// RVA 0x7A8A0; ??$Sample@$0FL@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_91(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A8A0U)));
    target(p0, p1);
}

// RVA 0x7A900; ??$Sample@$0FI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_88(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A900U)));
    target(p0, p1);
}

// RVA 0x7A960; ??$Sample@$0FJ@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_89(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A960U)));
    target(p0, p1);
}

// RVA 0x7A9E8; ??$StretchScanline@$09$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A9E8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AA74; ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AA74U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AB08; ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB08U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AB08; ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB08U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AB9C; ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB9CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AC30; ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AC30U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7ACC4; ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7ACC4; ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7ACC4; ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AD58; ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD58U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7ADEC; ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ADECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AE78; ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AE78U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AF2C; ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF2CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AF2C; ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF2CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7AFE0; ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AFE0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B094; ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B094U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B148; ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B148; ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B148; ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B148U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B1FC; ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B1FCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B2B0; ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B2B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B2B0; ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B2B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B354; ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B354U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B354; ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B354U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B420; ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B420U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B420; ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B420U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B420; ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B420U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B420; ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B420U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B4EC; ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B4ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B4EC; ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B4ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B5B8; ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B5B8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B5B8; ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B5B8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B684; ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B684U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B684; ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B684U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B770; ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B770U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B770; ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B770U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B884; ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B884U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B884; ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B884U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B884; ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B884U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B884; ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B884U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B998; ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B998U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7B998; ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B998U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BAAC; ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAACU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BAAC; ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAACU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BBC0; ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BCD4; ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BCD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BCD4; ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BCD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BDE8; ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BDE8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BEC0; ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BEC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BFC4; ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BFC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7BFC4; ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BFC4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C0C8; ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0C8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C1CC; ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C1CCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C2D0; ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C2D0; ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C2D0; ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2D0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C3D4; ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C3D4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C4D8; ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C4D8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C564; ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C564U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C5F8; ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C5F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C5F8; ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C5F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C68C; ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C68CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C720; ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C720U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C7B4; ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C7B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C7B4; ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C7B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C7B4; ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C7B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C848; ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C848U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7C8E0; ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_0(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C8E0U)));
    return target(p0);
}

// RVA 0x7C8F0; ??$WritePixel@$09@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_10(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C8F0U)));
    target(p0, p1);
}

// RVA 0x7C9A0; ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_24(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    target(p0, p1);
}

// RVA 0x7CA50; ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_28(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CA50U)));
    target(p0, p1);
}

// RVA 0x7CA50; ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_29(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CA50U)));
    target(p0, p1);
}

// RVA 0x7CAF0; ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_85(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CAF0U)));
    target(p0, p1);
}

// RVA 0x7CB80; ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_86(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB80U)));
    target(p0, p1);
}

// RVA 0x7DA00; ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_4__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DA00U)));
    return target(self, p0, p1);
}

// RVA 0x7DA74; ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z; PDB internal.
inline void global_ConvertingRotatingStretchBlt(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DA74U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7DD84; ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD84U)));
    target(self);
}

// RVA 0x7DDE0; ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDE0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x7DE10; ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DE70; ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DF10; ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DF10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E180; ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E180U)));
    return target(self, p0);
}

// RVA 0x7E1B0; ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E1B0U)));
    return target(self, p0);
}

// RVA 0x7E1E0; ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsDIBSection_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E1E0U)));
    target(self, p0);
}

// RVA 0x7E200; ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E200U)));
    target(self, p0);
}

// RVA 0x7E230; ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E230U)));
    return target(self, p0);
}

// RVA 0x7E250; ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E250U)));
    return target(self, p0);
}

// RVA 0x7EC10; ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceDataForDIB(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EC10U)));
    return target(self, p0);
}

// RVA 0x7EF10; ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EF10U)));
    return target(self, p0);
}

// RVA 0x7F0C0; ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIHMDEmulatedOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F0C0U)));
    return target(self);
}

// RVA 0x7F0D0; ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetOwnerDevice(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F0D0U)));
    return target(self, p0, p1);
}

// RVA 0x7F1B0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F1B0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F1B0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F1B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F2B0; ?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetStereoCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F2B0U)));
    return target(self, p0);
}

// RVA 0x7F310; ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsCompatibleWithDevice(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F310U)));
    return target(p0, p1);
}

// RVA 0x7F3A0; ?IsGetDescCacheDirty@CDXGIOutput@@SA_NKKAEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsGetDescCacheDirty(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = bool (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3A0U)));
    return target(p0, p1, p2);
}

// RVA 0x7F3E8; ?IsInternalTopology@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsInternalTopology(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3E8U)));
    return target(self);
}

// RVA 0x7F480; ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsDIBSection_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F480U)));
    target(self, p0, p1);
}

// RVA 0x7F4A0; ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4A0U)));
    target(self, p0, p1);
}

// RVA 0x7F4F0; ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4F0U)));
    return target(self, p0, p1);
}

// RVA 0x7F600; ?OverwriteRef@CDXGIOutput@@QEAAXPEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_OverwriteRef(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F600U)));
    target(self, p0);
}

// RVA 0x7F720; ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F720U)));
    return target(self, p0, p1);
}

// RVA 0x7F720; ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F720U)));
    return target(self, p0, p1);
}

// RVA 0x7F814; ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z; PDB internal.
inline void global_ResolvingNonConvertingCopy(void* p0, void* p1, void* p2, const void* p3) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F814U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7FA10; ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA10U)));
    return target(self, p0);
}

// RVA 0x7FAE8; ?SetGamma@CDXGIOutput@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGamma(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FAE8U)));
    return target(self, p0);
}

// RVA 0x7FBE0; ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FBE0U)));
    return target(self, p0);
}

// RVA 0x7FD90; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FD90; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FD90; ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FDAC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7FDAC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___489697e8e60145c9(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7FDAC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___eda45c36a695d888(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FDACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7FFD0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___96ab26afe3a2fe34(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FFD0U)));
    return target(self, p0, p1);
}

// RVA 0x7FFD0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___b25c83b6edb1088b(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FFD0U)));
    return target(self, p0, p1);
}

// RVA 0x80000; ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80000U)));
    return target(self, p0, p1);
}

// RVA 0x800F0; ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ; PDB internal.
inline void CSourceBitsExistingDXGISurface_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x800F0U)));
    target(self);
}

// RVA 0x80174; ?gammaToLinear@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_gammaToLinear(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80174U)));
    return target(p0);
}

// RVA 0x801B0; ?linearToGamma@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_linearToGamma(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x801B0U)));
    return target(p0);
}

// RVA 0x802B0; ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t float16_toFloat32_AsUINT32Bits(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x802B0U)));
    return target(self);
}

// RVA 0x82890; ??4?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionDevice__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82890U)));
    return target(self, p0);
}

// RVA 0x82890; ??4?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionVisual__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82890U)));
    return target(self, p0);
}

// RVA 0x828E4; ??4?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@QEAAAEAU01@$$QEAU01@@Z; PDB internal.
[[nodiscard]] inline void* com_ptr_struct_winrt__impl__IRestrictedErrorInfo__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828E4U)));
    return target(self, p0);
}

// RVA 0x828E4; ??4IUnknown@Foundation@Windows@winrt@@QEAAAEAU0123@$$QEAU0123@@Z; PDB internal.
[[nodiscard]] inline void* IUnknown_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828E4U)));
    return target(self, p0);
}

// RVA 0x82984; ??RAsyncActionCompletedHandler@Foundation@Windows@winrt@@QEBA@AEBUIAsyncAction@123@AEBW4AsyncStatus@123@@Z; PDB internal.
inline void AsyncActionCompletedHandler_operator(const void* self, const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82984U)));
    target(self, p0, p1);
}

// RVA 0x82AEC; ?AddAppCompatPolicy@@YAXPEBGPEBU_EVENT_DESCRIPTOR@@0@Z; PDB internal.
inline void global_AddAppCompatPolicy(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82AECU)));
    target(p0, p1, p2);
}

// RVA 0x82D70; ?AddAppCompatPolicyForModeChangeOnLaunch@@YAXXZ; PDB internal.
inline void global_AddAppCompatPolicyForModeChangeOnLaunch() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D70U)));
    target();
}

// RVA 0x82E30; ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModuleT_class_CModule__AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E30U)));
    return target(self, p0);
}

// RVA 0x82E60; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_b6e715c0a46d69a1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E60U)));
    return target(self);
}

// RVA 0x82E80; ?AddRef@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_de608639e10bb673(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E80U)));
    return target(self);
}

// RVA 0x82F00; ?AddRef@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F00U)));
    return target(self);
}

// RVA 0x82F20; ?AddRef@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F20U)));
    return target(self);
}

// RVA 0x82F50; ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F50U)));
    return target(self);
}

// RVA 0x82F50; ?AddRef@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F50U)));
    return target(self);
}

// RVA 0x82F64; ?ApplyModeChangeOnLaunchPreference@CModule@@QEAAXAEAW4ModeChangeOnLaunchType@@@Z; PDB internal.
inline void CModule_ApplyModeChangeOnLaunchPreference(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F64U)));
    target(self, p0);
}

// RVA 0x82F8C; ?ApplyResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F8CU)));
    return target(self);
}

// RVA 0x83210; ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z; PDB internal.
inline void ATL_AtlCallTermFunc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83210U)));
    target(self, p0);
}

// RVA 0x8328C; ?Attach@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8328CU)));
    target(self, p0);
}

// RVA 0x8328C; ?Attach@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXPEAUID3D12Fence@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8328CU)));
    target(self, p0);
}

// RVA 0x8328C; ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CComPtrBase_struct_IDXGIResource__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8328CU)));
    target(self, p0);
}

// RVA 0x8328C; ?Attach@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAXPEAUIDCompositionVisual@@@Z; PDB internal.
inline void ComPtr_struct_IDCompositionVisual__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8328CU)));
    target(self, p0);
}

// RVA 0x832C8; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x832C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x83438; ?ClearResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83438U)));
    return target(self);
}

// RVA 0x834E0; ?CompatShimExists@CModule@@AEAA_NPEBD@Z; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimExists(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x834E0U)));
    return target(self, p0);
}

// RVA 0x83618; ?ConfigureRelativeSize@DCompositionInfo@CLazyModule@@CAJPEAUIVisual@Composition@UI@Windows@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_ConfigureRelativeSize(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83618U)));
    return target(p0);
}

// RVA 0x836E0; ?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTCacheHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x836E0U)));
    return target(self, p0);
}

// RVA 0x83720; ?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTGetCachedHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83720U)));
    return target(self, p0);
}

// RVA 0x83760; ?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTQueryAdapterInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83760U)));
    return target(self, p0);
}

// RVA 0x837A0; ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z; PE export.
inline void global_DXGIDumpJournal(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x837A0U)));
    target(p0);
}

// RVA 0x83820; ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGIGetDebugInterface1Impl(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83820U)));
    return target(p0, p1, p2);
}

// RVA 0x838E4; ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z; PDB internal.
inline void global_DXGIOutputMessage(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, const void* p5) {
    using Fn = void (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x838E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x839E8; ?DestroySprite@DCompositionInfo@CLazyModule@@AEAAX_N@Z; PDB internal.
inline void DCompositionInfo_DestroySprite(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x839E8U)));
    target(self, p0);
}

// RVA 0x83AA0; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83AA0U)));
    return target(self, p0);
}

// RVA 0x83AD0; ?DisconnectObject@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83AD0U)));
    return target(self, p0);
}

// RVA 0x83AF4; ?DoModeChangeOnLaunch@@YA_NPEAUCompatShimModeChangeInfo@@@Z; PDB internal.
[[nodiscard]] inline bool global_DoModeChangeOnLaunch(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83AF4U)));
    return target(p0);
}

// RVA 0x83EB8; ?ETWWrite@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83EB8U)));
    target(self);
}

// RVA 0x84228; ?EnsureSprite@DCompositionInfo@CLazyModule@@AEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_EnsureSprite(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84228U)));
    return target(self, p0);
}

// RVA 0x843CC; ?EnsureStackSnapshot@?$DelegateTraits@$0?0@WRL@Microsoft@@SAXJ@Z; PDB internal.
inline void DelegateTraits_-1__EnsureStackSnapshot(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x843CCU)));
    target(p0);
}

// RVA 0x8447C; ?FindAutoSRPackageInfo@@YAJPEADPEA_KPEAUPACKAGE_VERSION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindAutoSRPackageInfo(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8447CU)));
    return target(p0, p1, p2);
}

// RVA 0x845D4; ?FindPackagePathAndInfo@@YAJPEBGPEADPEA_KPEAUPACKAGE_VERSION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindPackagePathAndInfo(const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x845D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x84A00; ?GetBufferUpgradeNotificationShown@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_GetBufferUpgradeNotificationShown(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84A00U)));
    return target(self);
}

// RVA 0x87A00; ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87A00U)));
    return target(self, p0);
}

// RVA 0x87AB0; ?GetLockCount@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87AB0U)));
    return target(self);
}

// RVA 0x87AC0; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87AC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x87B20; ?GetMarshalSizeMax@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87B20U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x87C78; ?GetSwapChainByCompositionSurface@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChainByCompositionSurface(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87C78U)));
    return target(self, p0);
}

// RVA 0x87CF8; ?GetTargetForModeChangePref@@YAJIPEAH00@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTargetForModeChangePref(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87CF8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x88730; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88730U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x88790; ?GetUnmarshalClass@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAU74@@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88790U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x887F0; ?GetWeakReference@?$weak_source@$00$00@impl@winrt@@UEAAHPEAPEAUIWeakReference@23@@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__GetWeakReference(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x887F0U)));
    return target(self, p0);
}

// RVA 0x88890; ?HasAnyHdrOutputPaths@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_HasAnyHdrOutputPaths() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88890U)));
    return target();
}

// RVA 0x88BB8; ?InitDedicatedMemoryForUMA@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitDedicatedMemoryForUMA(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BB8U)));
    target(self);
}

// RVA 0x88C5C; ?InitPresentEffectsPackageVersion@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsPackageVersion(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88C5CU)));
    target(self);
}

// RVA 0x88D64; ?InitVBlankVirtualization@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitVBlankVirtualization(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D64U)));
    target(self);
}

// RVA 0x88E00; ?Invoke@?$delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHandler__class__3ed84069f14d54f4(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E00U)));
    return target(self, p0, p1);
}

// RVA 0x8907C; ?IsPresentEffectsPackagePresent@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsPresentEffectsPackagePresent(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8907CU)));
    return target(self);
}

// RVA 0x890D0; ?LoadEffects@CModule@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x890D0U)));
    return target(self, p0);
}

// RVA 0x895B0; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x895B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x89610; ?MarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@2I2I@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89610U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x89770; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_1a54307806944dfa(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89770U)));
    return target(self, p0, p1);
}

// RVA 0x89810; ?QueryInterface@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_8998870e92d65a50(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89810U)));
    return target(self, p0, p1);
}

// RVA 0x89880; ?QueryInterface@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89880U)));
    return target(self, p0, p1);
}

// RVA 0x89910; ?QueryInterface@?$weak_source@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89910U)));
    return target(self, p0, p1);
}

// RVA 0x89970; ?QueryInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89970U)));
    return target(self, p0, p1);
}

// RVA 0x899AC; ?ReapplyLaunchMode@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ReapplyLaunchMode(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x899ACU)));
    return target(self);
}

// RVA 0x89A04; ?RegisterDetourCall@CModule@@QEAAXAEBUDetourCallInfo@@@Z; PDB internal.
inline void CModule_RegisterDetourCall(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89A04U)));
    target(self, p0);
}

// RVA 0x89AF0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_c15dc4ec3f986276(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89AF0U)));
    return target(self);
}

// RVA 0x89B60; ?Release@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_bcbab7ed2d41c354(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B60U)));
    return target(self);
}

// RVA 0x89C30; ?Release@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89C30U)));
    return target(self);
}

// RVA 0x89C80; ?Release@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89C80U)));
    return target(self);
}

// RVA 0x89CB0; ?Release@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89CB0U)));
    return target(self);
}

// RVA 0x89D00; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89D00U)));
    return target(self, p0);
}

// RVA 0x89D30; ?ReleaseMarshalData@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89D30U)));
    return target(self, p0);
}

// RVA 0x89D54; ?RemoveAllComposition@DCompositionInfo@CLazyModule@@QEAAXXZ; PDB internal.
inline void DCompositionInfo_RemoveAllComposition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89D54U)));
    target(self);
}

// RVA 0x89E28; ?RemoveAppCompatPolicy@@YAXPEAPEBGIPEBG@Z; PDB internal.
inline void global_RemoveAppCompatPolicy(const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E28U)));
    target(p0, p1, p2);
}

// RVA 0x8A0E0; ?RemoveComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_RemoveComposition(void* self, bool p0, void* p1) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0E0U)));
    return target(self, p0, p1);
}

// RVA 0x8B000; ?ResetCompatValues@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B000U)));
    target(self);
}

// RVA 0x8B070; ?Resolve@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B070U)));
    return target(self, p0, p1);
}

// RVA 0x8B0B4; ?SafeDecrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeDecrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B0B4U)));
    return target(self, p0);
}

// RVA 0x8B0B4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B0B4U)));
    return target(self, p0);
}

// RVA 0x8B0E0; ?SafeIncrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeIncrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B0E0U)));
    return target(self, p0);
}

// RVA 0x8B0E0; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B0E0U)));
    return target(self, p0);
}

// RVA 0x8B110; ?SetBufferUpgradeNotificationShown@CModule@@QEAAX_N@Z; PDB internal.
inline void CModule_SetBufferUpgradeNotificationShown(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B110U)));
    target(self, p0);
}

// RVA 0x8B168; ?SetSwapChain@DCompositionInfo@CLazyModule@@AEAAJPEBVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_SetSwapChain(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B168U)));
    return target(self, p0);
}

// RVA 0x8B360; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B360U)));
    return target(self);
}

// RVA 0x8B360; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B360U)));
    return target(self);
}

// RVA 0x8B36C; ?ShowNotification@CModule@@QEAAXK@Z; PDB internal.
inline void CModule_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B36CU)));
    target(self, p0);
}

// RVA 0x8B710; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B710U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8B740; ?UnmarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B740U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8B770; ?UpdateComposition@DCompositionInfo@CLazyModule@@QEAAJPEBVCDXGISwapChain@@PEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_UpdateComposition(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B770U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8BDD0; ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_UpdateGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BDD0U)));
    target(self, p0);
}

// RVA 0x8C3B0; ?UpdateHMDEmulationStatus@@YAJ_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_UpdateHMDEmulationStatus(bool p0) {
    using Fn = std::int32_t (*)(bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C3B0U)));
    return target(p0);
}

// RVA 0x8C418; ?UpdateSystemPowerStatus@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_UpdateSystemPowerStatus(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C418U)));
    return target(self);
}

// RVA 0x8C480; ?WindowedSwapEffectUpgradeWriteApplicableFlag@CModule@@QEAAXXZ; PDB internal.
inline void CModule_WindowedSwapEffectUpgradeWriteApplicableFlag(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C480U)));
    target(self);
}

// RVA 0x8DC3C; ?decrement_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_decrement_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC3CU)));
    return target(self);
}

// RVA 0x8DC48; ?decrement_strong@?$weak_ref@$00$00@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__decrement_strong(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC48U)));
    return target(self);
}

// RVA 0x8DC70; ?fallback_submit_threadpool_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_fallback_submit_threadpool_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC70U)));
    target(self, p0, p1);
}

// RVA 0x8E058; ?hresult_from_win32@impl@winrt@@YAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_hresult_from_win32(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E058U)));
    return target(self, p0);
}

// RVA 0x8E070; ?increment_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_increment_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E070U)));
    return target(self);
}

// RVA 0x8E084; ?make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@12@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_make_marshaler(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E084U)));
    return target(self, p0, p1);
}

// RVA 0x8E404; ?query_interface@implements_delegate_base@impl@winrt@@QEAAIAEBUguid@3@PEAPEAXPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@23@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_query_interface(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E404U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8E5B0; ?report_failed_invoke@impl@winrt@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool impl_report_failed_invoke(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E5B0U)));
    return target(self);
}

// RVA 0x8E740; ?resume_apartment_callback@impl@winrt@@YAHPEAUcom_callback_args@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_resume_apartment_callback(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E740U)));
    return target(self, p0);
}

// RVA 0x8E860; ?resume_background_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_resume_background_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E860U)));
    target(self, p0, p1);
}

// RVA 0x8EB74; ?throw_last_error@winrt@@YAXAEBUslim_source_location@impl@1@@Z; PDB internal.
inline void winrt_throw_last_error(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EB74U)));
    target(self, p0);
}

// RVA 0x8EC04; ?unconditional_release_ref@?$com_ptr@U?$weak_ref@$00$00@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__weak_ref_1__1____unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EC04U)));
    target(self);
}

// RVA 0x91104; ??R<lambda_3064d8def775c34a153ac9d1100e8714>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory2@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_3064d8def775c34a153ac9d1100e8714__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91104U)));
    target(self, p0);
}

// RVA 0x91274; ??R<lambda_5a9d584c5c1711b0b2473a68e2a5f072>@@QEBA@XZ; PDB internal.
inline void lambda_5a9d584c5c1711b0b2473a68e2a5f072__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91274U)));
    target(self);
}

// RVA 0x91328; ??R<lambda_930bbcfd942319ce1be20bd9a1fa45c9>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_930bbcfd942319ce1be20bd9a1fa45c9__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91328U)));
    target(self, p0);
}

// RVA 0x91B40; ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91B40U)));
    return target(self);
}

// RVA 0x91DE4; ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CheckOcclusion(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91DE4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x92270; ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_CloseAdapters(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92270U)));
    target(self, p0, p1);
}

// RVA 0x922E0; ?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateExclusiveWindowlessSwapChain(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x922E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9255C; ?CreateIndirectSwapChainWithLockOwnerImpl@CDXGIFactory@@AEAAJPEAUILockOwner@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainWithLockOwnerImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9255CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x927A4; ?CreateOutputFromHandle@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAXPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateOutputFromHandle(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x927A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x929E0; ?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDAFromHandle(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x929E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x92A70; ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92A70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92BB0; ?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMFromHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92BB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92C40; ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92C40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x92E70; ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92E70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x92E90; ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92E90U)));
    return target(self, p0);
}

// RVA 0x93170; ?DumpProducer@CDXGIFactory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93170U)));
    return target(self);
}

// RVA 0x9334C; ?ETWWrite@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9334CU)));
    target(self);
}

// RVA 0x93560; ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93560U)));
    return target(self, p0, p1);
}

// RVA 0x93BA0; ?GetCompatShimInfo@CDXGIFactory@@UEAAXPEAUDXGI_COMPATSHIM_INFO@@@Z; PDB internal.
inline void CDXGIFactory_GetCompatShimInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93BA0U)));
    target(self, p0);
}

// RVA 0x93C40; ?GetCreationFlags@CDXGIFactory@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93C40U)));
    return target(self);
}

// RVA 0x94120; ?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDFlipOutput(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94120U)));
    return target(self);
}

// RVA 0x94140; ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94140U)));
    return target(self, p0, p1);
}

// RVA 0x94140; ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94140U)));
    return target(self, p0, p1);
}

// RVA 0x942E0; ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x942E0U)));
    return target(self, p0, p1);
}

// RVA 0x942E0; ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x942E0U)));
    return target(self, p0, p1);
}

// RVA 0x94350; ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94350U)));
    return target(self, p0, p1, p2);
}

// RVA 0x943F0; ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x943F0U)));
    return target(self, p0, p1);
}

// RVA 0x94490; ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z; PDB internal.
inline void CDXGIFactory_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94490U)));
    target(self, p0);
}

// RVA 0x944B0; ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x944B0U)));
    return target(self, p0);
}

// RVA 0x944C0; ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISurfaceDIBSection_Init(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x944C0U)));
    return target(self, p0, p1);
}

// RVA 0x945DC; ?IsPowerSettingsForcingPowerSavingGpuPreference@CDXGIFactory@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIFactory_IsPowerSettingsForcingPowerSavingGpuPreference() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x945DCU)));
    return target();
}

// RVA 0x94630; ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94630U)));
    return target(self);
}

// RVA 0x94680; ?LOEnter@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94680U)));
    target(self);
}

// RVA 0x946A0; ?LOLeave@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946A0U)));
    target(self);
}

// RVA 0x946C0; ?LOTryEnter@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946C0U)));
    return target(self);
}

// RVA 0x946E0; ?LoadEffects@CDXGIFactory@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946E0U)));
    return target(self, p0);
}

// RVA 0x946EC; ?OnAltEnter@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_OnAltEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946ECU)));
    target(self);
}

// RVA 0x95510; ?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95510U)));
    return target(self, p0, p1);
}

// RVA 0x955D0; ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z; PDB internal.
inline void CDXGIFactory_RegistryAppOnHMDChangedCallback(bool p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(bool, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x955D0U)));
    target(p0, p1, p2);
}

// RVA 0x95BC0; ?ResetCompatValues@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95BC0U)));
    target(self);
}

// RVA 0x95C10; ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95C10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x95C74; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95C74U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x95E90; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetP_4dbb826914651c27(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95E90U)));
    return target(self, p0, p1);
}

// RVA 0x95EC0; ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__Set_693474253f7df377(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95EC0U)));
    return target(self, p0, p1);
}

// RVA 0x95EF0; ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95EF0U)));
    return target(self, p0, p1);
}

// RVA 0x95F64; ?Signal12@EffectsInfo@CDXGISwapChain@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void EffectsInfo_Signal12(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95F64U)));
    target(self, p0);
}

// RVA 0x96244; ?TryApplyPreference@?$consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference@UIDisplayMuxAppPreference@Internal@Display@Devices@Windows@winrt@@@impl@winrt@@QEBA@XZ; PDB internal.
inline void consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference_struct_winrt__a28cf32faf704ee3(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96244U)));
    target(self);
}

// RVA 0x96290; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96290U)));
    return target(self);
}

// RVA 0x96780; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96780U)));
    return target();
}

// RVA 0x96FB4; ?unconditional_release_ref@?$com_ptr@UIApartmentShutdown@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_IApartmentShutdown__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96FB4U)));
    target(self);
}

// RVA 0x970F0; ??$?RAEAUansistring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUansistring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x970F0U)));
    return target(self, p0);
}

// RVA 0x97150; ??$?RAEAUstring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUstring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__string_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97150U)));
    return target(self, p0);
}

// RVA 0x971B0; ??$?RUsize_tag@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAUsize_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__size_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x971B0U)));
    return target(self, p0);
}

// RVA 0x971FC; ??$?RV?$nvp@AEAD@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAD@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x971FCU)));
    return target(self, p0);
}

// RVA 0x97288; ??$?RV?$nvp@AEAE@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAE@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97288U)));
    return target(self, p0);
}

// RVA 0x972DC; ??$?RV?$nvp@AEAN@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAN@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_double(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x972DCU)));
    return target(self, p0);
}

// RVA 0x973C0; ??$?RV?$nvp@Uansistring_tag@tson@@@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@Uansistring_tag@tson@@@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x973C0U)));
    return target(self, p0);
}

// RVA 0x973F0; ??$?RV?$nvp@_N@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@_N@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_bool(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x973F0U)));
    return target(self, p0);
}

// RVA 0x97704; ??$process@V?$nvp@AEAG@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAG@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_unsigned_short(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97704U)));
    target(self, p0);
}

// RVA 0x97760; ??$process@V?$nvp@AEAJ@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAJ@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_long(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97760U)));
    target(self, p0);
}

// RVA 0x977B8; ??$process@V?$nvp@AEAUansistring_tag@tson@@@tson@@V?$nvp@AEAI@2@V?$nvp@AEAUstring_tag@tson@@@2@V12@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAUansistring_tag@tson@@@1@$$QEAV?$nvp@AEAI@1@$$QEAV?$nvp@AEAUstring_tag@tson@@@1@0@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_struct_tson__ansistring_tag_____class_ts_1ee86250abd8b594(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x977B8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x97978; ??$push_back@E@write_buffer@tson@@QEAA_NAEBE@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_unsigned_char(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97978U)));
    return target(self, p0);
}

// RVA 0x97978; ??$push_back@W4archive_marker@details@tson@@@write_buffer@tson@@QEAA_NAEBW4archive_marker@details@1@@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_enum_tson__details__archive_marker(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97978U)));
    return target(self, p0);
}

// RVA 0x9827C; ?AddAppCompatHighDPIAwareRegKey@@YAXXZ; PDB internal.
inline void global_AddAppCompatHighDPIAwareRegKey() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9827CU)));
    target();
}

// RVA 0x982D0; ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_AddUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x982D0U)));
    target(p0);
}

// RVA 0x9832C; ?Apply@?$ScopedDxDbUserSetting@$0BC@UDXDB_APP_STATUS@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ScopedDxDbUserSetting_18__struct_DXDB_APP_STATUS__Apply(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9832CU)));
    return target(self);
}

// RVA 0x983E0; ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x983E0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x983FC; ?CreateEffectsD3D12DeviceAndQueue@CDXGISwapChain@@AEAAJAEAUEffectsInfo@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateEffectsD3D12DeviceAndQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x983FCU)));
    return target(self, p0);
}

// RVA 0x98A4C; ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_CreateFocusProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98A4CU)));
    target(self, p0);
}

// RVA 0x98B54; ?CreateFullscreenProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98B54U)));
    target(self, p0);
}

// RVA 0x98CB0; ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateHybridFSSurfaces(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98CB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x990C8; ?DisableEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_DisableEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x990C8U)));
    target(self);
}

// RVA 0x99270; ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z; PDB internal.
inline void CDXGISwapChain_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99270U)));
    target(self, p0);
}

// RVA 0x99284; ?EnsureInternalQueue@EffectsInfo@CDXGISwapChain@@QEAAJPEAVCD3D12Device@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t EffectsInfo_EnsureInternalQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99284U)));
    return target(self, p0);
}

// RVA 0x99458; ?ExecuteEffect@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@PEAU2@0@Z; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ExecuteEffect(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99458U)));
    return target(self, p0, p1);
}

// RVA 0x9951C; ?FLOAT_to_SRGB@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_FLOAT_to_SRGB(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9951CU)));
    return target(p0);
}

// RVA 0x99560; ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99560U)));
    return target(self, p0);
}

// RVA 0x995E0; ?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z; PDB internal.
inline void CDXGISwapChain_GetBufferLayoutInfoTest(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x995E0U)));
    target(self, p0);
}

// RVA 0x9A080; ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A080U)));
    return target(self, p0, p1);
}

// RVA 0x9A8D0; ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A8D0U)));
    return target(self, p0);
}

// RVA 0x9A910; ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A910U)));
    return target(self, p0);
}

// RVA 0x9A950; ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z; PDB internal.
inline void CD3D12Device_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A950U)));
    target(self, p0, p1);
}

// RVA 0x9A960; ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A960U)));
    return target(self, p0);
}

// RVA 0x9AAE0; ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMonitorRect(const void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AAE0U)));
    return target(self, p0, p1);
}

// RVA 0x9AC20; ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z; PDB internal.
inline void CDXGISwapChain_GetMultiplaneOverlayPriority(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC20U)));
    target(self, p0, p1);
}

// RVA 0x9ACC0; ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ACC0U)));
    return target(self, p0, p1);
}

// RVA 0x9ACE0; ?GetPresentationEffectsInfo@CDXGISwapChain@@UEAAXPEAUDXGI_PRESENT_EFFECTS_INFO@@@Z; PDB internal.
inline void CDXGISwapChain_GetPresentationEffectsInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ACE0U)));
    target(self, p0);
}

// RVA 0x9AD80; ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AD80U)));
    return target(self, p0);
}

// RVA 0x9ADC0; ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ADC0U)));
    return target(self, p0);
}

// RVA 0x9AE90; ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AE90U)));
    return target(self, p0);
}

// RVA 0x9AF50; ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AF50U)));
    return target(self, p0, p1);
}

// RVA 0x9B070; ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B070U)));
    return target(self);
}

// RVA 0x9B084; ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InternalUCQueryInterface(void* p0, const void* p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B084U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x9B180; ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectUsingPrimaries(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B180U)));
    return target(self, p0);
}

// RVA 0x9B240; ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B240U)));
    return target(self);
}

// RVA 0x9B39C; ?OnSettingsChanged@CDXGISwapChain@@QEAAXPEAUDX_DATABASE_SETTING_CHANGE_PAYLOAD@@_N@Z; PDB internal.
inline void CDXGISwapChain_OnSettingsChanged(void* self, void* p0, bool p1) {
    using Fn = void (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B39CU)));
    target(self, p0, p1);
}

// RVA 0x9B590; ?OpenResourceFor11On12@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@AEAU?$unique_usecntptr@UIDXGIResource@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_OpenResourceFor11On12(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B590U)));
    return target(self, p0, p1);
}

// RVA 0x9B6D0; ?PowerNotificationCallback@CDXGISwapChain@@CAKPEAXK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_PowerNotificationCallback(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B6D0U)));
    return target(p0, p1, p2);
}

// RVA 0x9B710; ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B710U)));
    return target(self, p0, p1);
}

// RVA 0x9B72C; ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReCreateSwapchainBufferForProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B72CU)));
    return target(self, p0);
}

// RVA 0x9B97C; ?RegisterPowerNotificationCallback@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterPowerNotificationCallback(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B97CU)));
    target(self);
}

// RVA 0x9BB50; ?Release@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@AEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___30f933aee1d8adac(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BB50U)));
    return target(self);
}

// RVA 0x9C740; ?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C740U)));
    target(self, p0);
}

// RVA 0x9C750; ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CPrepWin32Sentinel_RestoreDesktopMode(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C750U)));
    target(self, p0);
}

// RVA 0x9C894; ?SetEffectsPassthrough@CDXGISwapChain@@AEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetEffectsPassthrough(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C894U)));
    target(self, p0);
}

// RVA 0x9C930; ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C930U)));
    return target(self, p0, p1);
}

// RVA 0x9CA78; ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldTerminateOnIndirectStall(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA78U)));
    return target(self);
}

// RVA 0x9CB2C; ?ShowNotification@CDXGISwapChain@@AEAAXK@Z; PDB internal.
inline void CDXGISwapChain_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CB2CU)));
    target(self, p0);
}

// RVA 0x9CD00; ?SupportsDeferredWait@EffectsInfo@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool EffectsInfo_SupportsDeferredWait(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CD00U)));
    return target(self);
}

// RVA 0x9CD10; ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CD10U)));
    target(self);
}

// RVA 0x9CD30; ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CD30U)));
    target(self);
}

// RVA 0x9CD50; ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CD50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9CD80; ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CD80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9CDA4; ?UnregisterSettingsChangedCallbacks@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UnregisterSettingsChangedCallbacks(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CDA4U)));
    target(self);
}

// RVA 0x9CE90; ?UpdateAppStatus@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdateAppStatus(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CE90U)));
    target(self);
}

// RVA 0x9CF44; ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UpdateEmulatedFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CF44U)));
    return target(self, p0);
}

// RVA 0x9D2AC; ?advance@read_buffer@tson@@QEAAPEAEXZ; PDB internal.
[[nodiscard]] inline void* read_buffer_advance(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D2ACU)));
    return target(self);
}

// RVA 0x9D300; ?clear@?$vector_nothrow@Utest_flag@tip2@@@tip2@@QEAAXXZ; PDB internal.
inline void vector_nothrow_struct_tip2__test_flag__clear(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D300U)));
    target(self);
}

// RVA 0x9D5B0; ?deserialize@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEAVinput_archive@tson@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___866ae4adfac5016a(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D5B0U)));
    target(self, p0);
}

// RVA 0x9D62C; ?end_update@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__end_update(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D62CU)));
    target(self);
}

// RVA 0x9D7D0; ?evaluate@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXXZ; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___dcb62e8091e7a718(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D7D0U)));
    target(self);
}

// RVA 0x9D7E4; ?evaluate@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D7E4U)));
    target(self);
}

// RVA 0x9D850; ?evaluate@_tip_DxgiEffectsTipTest@DxgiTipTests@@QEAAXXZ; PDB internal.
inline void tip_DxgiEffectsTipTest_evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D850U)));
    target(self);
}

// RVA 0x9DBC0; ?evaluate_flags@details@tip2@@YA_NAEBVtest_state@2@PEBUtest_requirement@2@11@Z; PDB internal.
[[nodiscard]] inline bool details_evaluate_flags(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = bool (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DBC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9DC88; ?find_flags_match@details@tip2@@YAPEBUtest_requirement@2@AEBVtest_state@2@PEBU32@_N@Z; PDB internal.
[[nodiscard]] inline const void* details_find_flags_match(void* self, const void* p0, const void* p1, bool p2) {
    using Fn = const void* (*)(void*, const void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9DCDC; ?finish@output_archive@tson@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_archive_finish(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DCDCU)));
    return target(self);
}

// RVA 0x9DD50; ?finishNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_finishNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DD50U)));
    target(self);
}

// RVA 0x9DED0; ?on_result@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXAEAUTipReportingInfo@@@Z; PDB internal.
inline void shared_data_0__0__0__on_result(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DED0U)));
    target(self, p0);
}

// RVA 0x9DFA4; ?push_node@input_archive@tson@@AEAAXXZ; PDB internal.
inline void input_archive_push_node(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DFA4U)));
    target(self);
}

// RVA 0x9E01C; ?reason_string@details@tip2@@YAPEBDPEBD@Z; PDB internal.
[[nodiscard]] inline const void* details_reason_string(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E01CU)));
    return target(self, p0);
}

// RVA 0x9E178; ?reset@?$unique_usecntptr@UID3D11DeviceContext5@@@@QEAAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11DeviceContext5__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E178U)));
    target(self, p0);
}

// RVA 0x9E178; ?reset@?$unique_usecntptr@UID3D11Fence@@@@QEAAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11Fence__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E178U)));
    target(self, p0);
}

// RVA 0x9E1F0; ?save_nothrow@tson@@YAXAEAVoutput_archive@1@AEAUtest_flag@tip2@@@Z; PDB internal.
inline void tson_save_nothrow(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E1F0U)));
    target(self, p0, p1);
}

// RVA 0x9E6F0; ?search@input_archive@tson@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_archive_search(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E6F0U)));
    return target(self);
}

// RVA 0x9EC4C; ?startNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_startNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC4CU)));
    target(self);
}

// RVA 0x9EC88; ?top@?$stack@W4node_type@output_archive@tson@@@details@tson@@QEAAAEAW4node_type@output_archive@3@XZ; PDB internal.
[[nodiscard]] inline void* stack_enum_tson__output_archive__node_type__top(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC88U)));
    return target(self);
}

// RVA 0x9ED00; ?write_name@output_archive@tson@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_archive_write_name(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ED00U)));
    return target(self, p0);
}

// RVA 0x9F340; ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass_ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F340U)));
    return target(self, p0);
}

// RVA 0x9F4F0; ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F4F0U)));
    return target(self, p0);
}

// RVA 0x9F520; ?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F520U)));
    return target(self, p0);
}

// RVA 0x9F540; ?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F540U)));
    return target(self, p0);
}

// RVA 0x9F560; ?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F560U)));
    return target(self, p0, p1);
}

// RVA 0x9F580; ?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F580U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F5A0; ?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F5A0U)));
    return target(self, p0, p1);
}

// RVA 0x9F5D0; ?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F5D0U)));
    return target(self, p0);
}

// RVA 0x9F5F0; ?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F5F0U)));
    return target(self, p0);
}

// RVA 0x9F610; ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F610U)));
    return target(self, p0);
}

// RVA 0x9F6F0; ?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F6F0U)));
    return target(self, p0);
}

// RVA 0x9F750; ?SetPlaneFlipAwaySignals@CDXGISwapChain@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F750U)));
    return target(self, p0, p1);
}

// RVA 0x9F8B0; ?SetPlaneFlipAwaySignals@CDXGISwapChainDWMLegacy@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F8B0U)));
    return target(self, p0, p1);
}

// RVA 0x9F8D0; ?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F8D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F8F0; ?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F8F0U)));
    return target(self, p0, p1);
}

// RVA 0x9F930; ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F930U)));
    return target(self, p0, p1);
}

// RVA 0x9FA20; ?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FA20U)));
    return target(self, p0, p1);
}

// RVA 0x9FB48; ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t VideoMemoryBudgetModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FB48U)));
    return target(self);
}

// RVA 0x9FC18; ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool StereoModuleData_IsStereoEnabledInternal() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FC18U)));
    return target();
}

// RVA 0x9FC70; ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FC70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9FD30; ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FD30U)));
    return target(self, p0, p1);
}

// RVA 0x9FDC0; ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z; PDB internal.
inline void CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FDC0U)));
    target(self, p0, p1);
}

// RVA 0x9FE30; ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FE30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9FED0; ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FED0U)));
    return target(self, p0, p1);
}

// RVA 0xA003C; ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterWindowMessageA(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA003CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xA0090; ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z; PDB internal.
inline void CDXGIFactory_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0090U)));
    target(self, p0);
}

// RVA 0xA0280; ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0280U)));
    target(self, p0);
}

// RVA 0xA0300; ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0300U)));
    target(self, p0);
}

// RVA 0xA0360; ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0360U)));
    target(self);
}

// RVA 0xA03A0; ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA03A0U)));
    target(self, p0);
}

// RVA 0xA11D0; ?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_Abandon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA11D0U)));
    return target(self);
}

// RVA 0xA1210; ?AcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer12(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1210U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA1330; ?AddBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1330U)));
    return target(self, p0);
}

// RVA 0xA14C0; ?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA14C0U)));
    return target(self, p0);
}

// RVA 0xA1688; ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAXPEAPEAUID3D12Resource@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Create(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1688U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA1C80; ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1C80U)));
    return target(p0);
}

// RVA 0xA1F6C; ?DoesDeviceSupportWddm2@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_DoesDeviceSupportWddm2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1F6CU)));
    return target(self);
}

// RVA 0xA1FD4; ?FindTableSlot12@CDXGIIndirectSwapChain@@AEAA_NPEAUID3D12Resource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot12(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1FD4U)));
    return target(self, p0, p1);
}

// RVA 0xA2018; ?FindTableSlot@CDXGIIndirectSwapChain@@AEAA_NPEAUIDXGIResource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2018U)));
    return target(self, p0, p1);
}

// RVA 0xA2240; ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGILightweightDevice_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2240U)));
    return target(self);
}

// RVA 0xA22F0; ?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGIIndirectSwapChain_GetHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA22F0U)));
    return target(self);
}

// RVA 0xA22FC; ?ProcessAcquire@CDXGIIndirectSwapChain@@AEAAJPEAU_D3DKMT_ACQUIRESWAPCHAIN@@PEAIPEAPEAUIDXGIResource@@PEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K5@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ProcessAcquire(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA22FCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA2750; ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2750U)));
    return target(self, p0, p1);
}

// RVA 0xA2790; ?ReleaseAndAcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer12(void* self, std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2790U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA2960; ?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ; PDB internal.
inline void CDXGILightweightDevice_ReleaseFromSwapChain(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2960U)));
    target(self);
}

// RVA 0xA2A00; ?RemoveBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2A00U)));
    return target(self, p0);
}

// RVA 0xA2AF0; ?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2AF0U)));
    return target(self, p0);
}

// RVA 0xA2C60; ?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput_2(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2C60U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2CD0; ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_StopIndirectDisplaySession(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2CD0U)));
    target(self, p0, p1);
}

// RVA 0xA2D40; ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA3490; ?LogCompatShimModeChangeInfo@CDXGITelemetryHelper@@QEAAXAEBUCompatShimModeChangeInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatShimModeChangeInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3490U)));
    target(self, p0);
}

// RVA 0xA35F0; ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA35F0U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA362C; ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA362CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA3B98; ?LogFullscreenPresentInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUFullscreenPresentInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogFullscreenPresentInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3B98U)));
    target(self, p0, p1);
}

// RVA 0xA4008; ?LogHybridScanOutInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUHybridScanOutTelemetryInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogHybridScanOutInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4008U)));
    target(self, p0, p1);
}

// RVA 0xA4160; ?LogTakeOwnershipCall@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogTakeOwnershipCall(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4160U)));
    target(self);
}

// RVA 0xA4F30; ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4F30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA4F60; ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4F60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA50C8; ?CreateInstance@?$CUseCountedObject@VCD3D12Fence@@@@SAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA50C8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA5160; ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5160U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA51BC; ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA51BCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA59B0; ?Flush@CD3D12Device@@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA59B0U)));
    return target(self, p0);
}

// RVA 0xA59F0; ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA59F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA5A80; ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetEvictionPriority(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5A80U)));
    return target(self, p0);
}

// RVA 0xA5A80; ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5A80U)));
    return target(self, p0);
}

// RVA 0xA5A90; ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5A90U)));
    return target(self, p0);
}

// RVA 0xA5AD0; ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5AD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA5B10; ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5B10U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA5B50; ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5B50U)));
    return target(self, p0);
}

// RVA 0xA5B70; ?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5B70U)));
    return target(self, p0, p1);
}

// RVA 0xA5B90; ?IsXBOX@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5B90U)));
    return target(self);
}

// RVA 0xA5C10; ?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5C10U)));
    return target(self, p0, p1);
}

// RVA 0xA5C98; ?OpenSharedResource1Extended@CD3D12Device@@QEAAJPEAXIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1Extended(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5C98U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA5DF0; ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5DF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA5E90; ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5E90U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA5EDC; ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentExtended(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA5EDCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xA64A0; ?QueryInterface@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SwapChainAssistant_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA64A0U)));
    return target(self, p0, p1);
}

// RVA 0xA6570; ?RemoveDevice@CD3D12Device@@UEAAXJ@Z; PDB internal.
inline void CD3D12Device_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6570U)));
    target(self, p0);
}

// RVA 0xA65B0; ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA65B0U)));
    return target(self);
}

// RVA 0xA65D0; ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA65D0U)));
    return target(self);
}

// RVA 0xA65E0; ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA65E0U)));
    return target(self);
}

// RVA 0xA6600; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6600U)));
    return target(self);
}

// RVA 0xA6640; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6640U)));
    return target(self);
}

// RVA 0xA6680; ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6680U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA66D0; ?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandleInternal(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA66D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA6700; ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6700U)));
    return target(self, p0);
}

// RVA 0xA6760; ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6760U)));
    return target(self, p0, p1);
}

// RVA 0xA6780; ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6780U)));
    return target(self, p0, p1);
}

// RVA 0xA67B0; ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA67B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA6850; ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA6850U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA68D0; ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA68D0U)));
    return target(self, p0, p1);
}

// RVA 0xA720C; ?AttachHelper@@YAJPEBD0PEAPEAXPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_AttachHelper(const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA720CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA72A8; ?DetachHelper@@YAXPEBDPEAPEAXPEAX@Z; PDB internal.
inline void global_DetachHelper(const void* p0, void* p1, void* p2) {
    using Fn = void (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA72A8U)));
    target(p0, p1, p2);
}

// RVA 0xA72F0; ?My_EnumDisplaySettingsA@@YAHPEBDKPEAU_devicemodeA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsA(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA72F0U)));
    return target(p0, p1, p2);
}

// RVA 0xA7310; ?My_EnumDisplaySettingsExA@@YAHPEBDKPEAU_devicemodeA@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExA(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7310U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA75C0; ?My_EnumDisplaySettingsExW@@YAHPEBGKPEAU_devicemodeW@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExW(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA75C0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA7880; ?My_EnumDisplaySettingsW@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsW(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7880U)));
    return target(p0, p1, p2);
}

// RVA 0xA78A0; ?My_GetDC@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* global_My_GetDC(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA78A0U)));
    return target(p0);
}

// RVA 0xA78F0; ?My_QueryDisplayConfig@@YAJIPEAIPEAUDISPLAYCONFIG_PATH_INFO@@0PEAUDISPLAYCONFIG_MODE_INFO@@PEAW4DISPLAYCONFIG_TOPOLOGY_ID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_QueryDisplayConfig(std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA78F0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA79C0; ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORD(void* p0, const void* p1, void* p2) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA79C0U)));
    return target(p0, p1, p2);
}

// RVA 0xA7A40; ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORDPresentAndNonZero(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7A40U)));
    return target(p0, p1);
}

// RVA 0xA7AB0; ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z; PDB internal.
inline void global_WaitCallback(void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7AB0U)));
    target(p0, p1, p2, p3);
}

// RVA 0xA7AD4; ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z; PDB internal.
inline void global_WaitWorker(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7AD4U)));
    target(p0, p1);
}

// RVA 0xA7C10; ?DwmUpdateProxyWindow@@YAXPEAUHWND__@@0@Z; PDB internal.
inline void global_DwmUpdateProxyWindow(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7C10U)));
    target(p0, p1);
}

// RVA 0xA7C6C; ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_PromoteWindowHelper(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7C6CU)));
    return target(self, p0);
}

// RVA 0xA7DA0; ?ShouldExitThread@ProxyWindow@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ProxyWindow_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA7DA0U)));
    return target(self);
}

// RVA 0xAF690; ?AddRef@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF690U)));
    return target(self);
}

// RVA 0xAF730; ?CheckSupport@CHDRConverter@@SAJPEAUDXGI_EFFECT_DATA_TONEMAPPER_IN@@PEAUDXGI_EFFECT_DATA_TONEMAPPER_OUT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_CheckSupport(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF730U)));
    return target(p0, p1, p2);
}

// RVA 0xAF8B8; ?Cleanup@CHDRConverter@@AEAAX_N@Z; PDB internal.
inline void CHDRConverter_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF8B8U)));
    target(self, p0);
}

// RVA 0xAF990; ?CreateEffect@AutoHDR@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHDR_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF990U)));
    return target(self, p0, p1);
}

// RVA 0xAFA1C; ?DetermineOutputFormat@CHDRConverter@@AEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DetermineOutputFormat(void* self, void* p0, std::uint32_t p1, void* p2, const void* p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFA1CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xAFB80; ?DeterminePaperWhiteNits@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DeterminePaperWhiteNits(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFB80U)));
    return target(self, p0);
}

// RVA 0xAFC70; ?Flush@CHDRConverter@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFC70U)));
    return target(self);
}

// RVA 0xAFE94; ?GetCompensatedMaxLuminance@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_GetCompensatedMaxLuminance(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFE94U)));
    return target(self, p0);
}

// RVA 0xB0274; ?InitializeInternal@CHDRConverter@@AEAAJPEAUIUnknown@@AEBW4DXGI_FORMAT@@1I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_InitializeInternal(void* self, void* p0, const void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0274U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB0734; ?OnPaperWhiteBrightnessChange@CHDRConverter@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnPaperWhiteBrightnessChange(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0734U)));
    return target(self);
}

// RVA 0xB09B0; ?OnStrengthChange@CHDRConverter@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnStrengthChange(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB09B0U)));
    return target(self, p0);
}

// RVA 0xB0A60; ?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0A60U)));
    return target(self, p0, p1);
}

// RVA 0xB0A60; ?QueryInterface@CSREffect@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0A60U)));
    return target(self, p0, p1);
}

// RVA 0xB0AD8; ?ReadAutoHDRRegConfig@CHDRConverter@@CAXPEA_NPEAW4MAXTVNITS@@PEAUSCREEN_SPLIT_MODES_VALUE@@@Z; PDB internal.
inline void CHDRConverter_ReadAutoHDRRegConfig(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0AD8U)));
    target(p0, p1, p2);
}

// RVA 0xB0B30; ?Release@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0B30U)));
    return target(self);
}

// RVA 0xB0C90; ?Reset@CHDRConverter@@UEAAXXZ; PDB internal.
inline void CHDRConverter_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0C90U)));
    target(self);
}

// RVA 0xB1914; ?CheckSupport@CHDRConverterDx12@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1914U)));
    return target(p0);
}

// RVA 0xB1990; ?Cleanup@CHDRConverterDx12@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1990U)));
    target(self, p0);
}

// RVA 0xB1A10; ?Cleanup@CRenderPassQuad@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1A10U)));
    target(self, p0);
}

// RVA 0xB1AD0; ?Cleanup@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilderDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1AD0U)));
    target(self, p0);
}

// RVA 0xB1C20; ?Cleanup@WaitableFence@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1C20U)));
    target(self, p0);
}

// RVA 0xB1C68; ?Create3DLutResource@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Create3DLutResource(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1C68U)));
    return target(self, p0);
}

// RVA 0xB1D7C; ?CreateCBSRDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1D7CU)));
    return target(self);
}

// RVA 0xB1FEC; ?CreateConstantBuffer@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_CreateConstantBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1FECU)));
    return target(self, p0);
}

// RVA 0xB2158; ?CreateRenderTargetDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2158U)));
    return target(self);
}

// RVA 0xB2284; ?CreateRootSignatureHelper@@YAJPEAUID3D12Device4@@AEAUCD3DX12_VERSIONED_ROOT_SIGNATURE_DESC@@PEAPEAUID3D12RootSignature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRootSignatureHelper(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2284U)));
    return target(p0, p1, p2);
}

// RVA 0xB2CE4; ?Initialize@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Initialize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2CE4U)));
    return target(self, p0, p1);
}

// RVA 0xB34A0; ?Initialize@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB34A0U)));
    return target(self, p0);
}

// RVA 0xB3550; ?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3550U)));
    return target(self, p0, p1);
}

// RVA 0xB35D0; ?UpdateShaderResource@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_NPEBUHDRConvertCb@@@Z; PDB internal.
inline void CShaderResourceBuilderDx12_UpdateShaderResource(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB35D0U)));
    target(self, p0, p1);
}

// RVA 0xB3690; ?WaitForAll@CHDRConverterDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3690U)));
    return target(self);
}

// RVA 0xB3DD0; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@AEAV?$CComPtr@UID3D11InputLayout@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3DD0U)));
    return target(self, p0);
}

// RVA 0xB3DD0; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@AEAV?$CComPtr@UID3D11PixelShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3DD0U)));
    return target(self, p0);
}

// RVA 0xB3DD0; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@AEAV?$CComPtr@UID3D11SamplerState@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3DD0U)));
    return target(self, p0);
}

// RVA 0xB3DD0; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@AEAV?$CComPtr@UID3D11VertexShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3DD0U)));
    return target(self, p0);
}

// RVA 0xB3E18; ?CheckSupport@CHDRConverterDx11@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3E18U)));
    return target(p0);
}

// RVA 0xB3F60; ?Cleanup@CHDRConverterDx11@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx11_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3F60U)));
    target(self, p0);
}

// RVA 0xB3FA0; ?Cleanup@CRenderPassQuad@RenderPassDx11@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3FA0U)));
    target(self, p0);
}

// RVA 0xB4B90; ?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4B90U)));
    return target(self, p0, p1);
}

// RVA 0xB4C30; ?WaitForAll@CHDRConverterDx11@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4C30U)));
    return target(self);
}

// RVA 0xB4C78; ?WaitForAll@CRenderPassQuad@RenderPassDx11@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4C78U)));
    return target(self);
}

// RVA 0xB5534; ?UnregisterCallback@CPaperWhiteBrightnessListener@@AEAAXK@Z; PDB internal.
inline void CPaperWhiteBrightnessListener_UnregisterCallback(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5534U)));
    target(self, p0);
}

// RVA 0xB5FD4; ?Cleanup@CSREffect@@AEAAX_N@Z; PDB internal.
inline void CSREffect_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5FD4U)));
    target(self, p0);
}

// RVA 0xB6060; ?CreateEffect@SREffect@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SREffect_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6060U)));
    return target(self, p0, p1);
}

// RVA 0xB617C; ?EnsureSRConfig@@YAXXZ; PDB internal.
inline void global_EnsureSRConfig() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB617CU)));
    target();
}

// RVA 0xB6490; ?Execute@CSREffect@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6490U)));
    return target(self, p0);
}

// RVA 0xB65D0; ?Flush@CSREffect@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB65D0U)));
    return target(self);
}

// RVA 0xB6C90; ?IsPassthrough@CSREffect@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6C90U)));
    return target(self);
}

// RVA 0xB6CD0; ?Release@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6CD0U)));
    return target(self);
}

// RVA 0xB6DB0; ?Reset@CSREffect@@UEAAXXZ; PDB internal.
inline void CSREffect_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6DB0U)));
    target(self);
}

// RVA 0xB6DC0; ?SetPassthrough@CSREffect@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6DC0U)));
    return target(self, p0);
}

// RVA 0xB6E1C; ?UpdateStatusCB@CSREffect@@AEAAJPEAUIDXGIResource@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_UpdateStatusCB(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6E1CU)));
    return target(self, p0, p1);
}

// RVA 0xB8434; ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ; PDB internal.
inline void CDSRProvider_CacheExtensionDllPath(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8434U)));
    target(self);
}

// RVA 0xB8598; ?CacheVariantInfo@CDSRProvider@SREffectRenderPassDx12@@IEAAJPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_CacheVariantInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8598U)));
    return target(self, p0);
}

// RVA 0xB90A0; ?Cleanup@CSREffectDx12@@UEAAX_N@Z; PDB internal.
inline void CSREffectDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB90A0U)));
    target(self, p0);
}

// RVA 0xB9208; ?Cleanup@CShaderRenderPass@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderRenderPass_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9208U)));
    target(self, p0);
}

// RVA 0xB92D8; ?Cleanup@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilder_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB92D8U)));
    target(self, p0);
}

// RVA 0xB9464; ?Cleanup@WaitableFence@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9464U)));
    target(self, p0);
}

// RVA 0xB94AC; ?CopyResourceHelper@@YAXPEAUID3D12GraphicsCommandList@@PEAUID3D12Resource@@1PEBUtagRECT@@II@Z; PDB internal.
inline void global_CopyResourceHelper(void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB94ACU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xB95C0; ?CreateCBSRDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB95C0U)));
    return target(self);
}

// RVA 0xB9790; ?CreateRenderTargetDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9790U)));
    return target(self);
}

// RVA 0xB98BC; ?CreateResources@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateResources(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB98BCU)));
    return target(self, p0);
}

// RVA 0xB9C28; ?DeviceSupportsCrossAdapterRT@@YA_NPEAUID3D12Device@@@Z; PDB internal.
[[nodiscard]] inline bool global_DeviceSupportsCrossAdapterRT(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9C28U)));
    return target(p0);
}

// RVA 0xB9CA0; ?EnsureRenderResourceForNode@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9CA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB9DF0; ?Execute@CSREffectDx12@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9DF0U)));
    return target(self, p0);
}

// RVA 0xB9E5C; ?Execute@CShaderRenderPass@SREffectRenderPassDx12@@QEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_Execute(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9E5CU)));
    return target(self, p0, p1);
}

// RVA 0xBBBF8; ?GetAspectRatioCorrectDimensions@@YAXAEBI000PEAUtagRECT@@@Z; PDB internal.
inline void global_GetAspectRatioCorrectDimensions(const void* p0, const void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBBF8U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xBC1F8; ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetDSRDevice(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC1F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBC4DC; ?GetDSRDeviceFactory@@YAJPEAPEAUID3D12DSRDeviceFactory@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDSRDeviceFactory(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC4DCU)));
    return target(p0);
}

// RVA 0xBC954; ?GetInputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetInputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC954U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBC9B4; ?GetOutputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOutputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBC9B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBCA14; ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@AEBUSRSwapChainInfo@2@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetSRDesc(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBCA14U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBD3E0; ?GetSrcFormatIntNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetSrcFormatIntNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD3E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xBD8E0; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_COMMON_IN@@AEAUDXGI_EFFECT_DATA_COMMON_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD8E0U)));
    return target(self, p0, p1);
}

// RVA 0xBDA00; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBDA00U)));
    return target(self, p0, p1);
}

// RVA 0xBE868; ?Initialize@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBE868U)));
    return target(self, p0);
}

// RVA 0xBE910; ?InitializeCommon@CSREffectDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeCommon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBE910U)));
    return target(self);
}

// RVA 0xBEB84; ?InitializeSREngine@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@PEAPEAUIDSRSuperResEngine@@PEAPEAUIDSRSuperResUpscaler@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeSREngine(void* self, const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBEB84U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xBEFE0; ?IsFallbackSR@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsFallbackSR(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBEFE0U)));
    return target(self);
}

// RVA 0xBEFEC; ?IsModelVersionSatisfied@MODEL_PACKAGE_PREFERENCE@@QEAA_NAEBU_GUID@@AEBI@Z; PDB internal.
[[nodiscard]] inline bool MODEL_PACKAGE_PREFERENCE_IsModelVersionSatisfied(void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBEFECU)));
    return target(self, p0, p1);
}

// RVA 0xBF02C; ?IsPackageVersionSatisfied@MODEL_PACKAGE_PREFERENCE@@QEAA_NGGG@Z; PDB internal.
[[nodiscard]] inline bool MODEL_PACKAGE_PREFERENCE_IsPackageVersionSatisfied(void* self, std::uint16_t p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = bool (*)(void*, std::uint16_t, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF02CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xBF080; ?IsPassthrough@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsPassthrough(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF080U)));
    return target(self);
}

// RVA 0xBF6D4; ?RectCoversBox@@YA_NAEBUtagRECT@@HHH@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversBox(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = bool (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF6D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xBF714; ?RectCoversResource@@YA_NAEBUtagRECT@@AEBUD3D12_RESOURCE_DESC@@H@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversResource(const void* p0, const void* p1, std::int32_t p2) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF714U)));
    return target(p0, p1, p2);
}

// RVA 0xBF9B0; ?SetPassthrough@CSREffectDx12@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBF9B0U)));
    return target(self, p0);
}

// RVA 0xBFA30; ?SignalFence@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFA30U)));
    return target(self, p0);
}

// RVA 0xBFA90; ?UpdateConstantBuffer@CSREffectDx12@@UEAAJPEBUSRConstantBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_UpdateConstantBuffer(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFA90U)));
    return target(self, p0);
}

// RVA 0xBFB50; ?UpdateShaderResource@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAXPEBUSRConstantBuffer@@@Z; PDB internal.
inline void CShaderResourceBuilder_UpdateShaderResource(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFB50U)));
    target(self, p0);
}

// RVA 0xBFBE0; ?WaitForAll@CSREffectDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFBE0U)));
    return target(self);
}

// RVA 0xBFC9C; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJAEB_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFC9CU)));
    return target(self, p0);
}

// RVA 0xBFD38; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFD38U)));
    return target(self);
}

// RVA 0xBFD48; ?WaitOnGPU@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnGPU(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFD48U)));
    return target(self, p0);
}

// RVA 0xBFDA0; ?WriteResourceToDisk@@YAJPEAUID3D12Resource@@IIPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteResourceToDisk(void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBFDA0U)));
    return target(p0, p1, p2, p3);
}

} // namespace windissect_calls
