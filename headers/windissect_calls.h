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
if (live_timestamp != 1364173404U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "93263bbef4f481aece8cb9183a66728bb0be7198d9f7e0c7eea5204d65b6e40f"; }

// RVA 0x2CFC; ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromRemoteDesktop(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CFCU)));
    target(self, p0, p1);
}

// RVA 0x2DC0; ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithQDC(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DC0U)));
    target(self, p0, p1);
}

// RVA 0x2E74; ?GetActivePathAndMode@CDXGIOutput@@QEAAJAEAUDISPLAYCONFIG_PATH_INFO@@AEAUDISPLAYCONFIG_MODE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetActivePathAndMode(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E74U)));
    return target(self, p0, p1);
}

// RVA 0x3284; ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3284U)));
    return target(p0);
}

// RVA 0x3380; ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3380U)));
    return target(self, p0, p1);
}

// RVA 0x33BC; ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutputInternal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, bool p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33BCU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3658; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____40043acae454ffa0(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3658U)));
    return target(p0);
}

// RVA 0x36B0; ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3880; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____c12d58ec801f6efd(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3880U)));
    return target(p0);
}

// RVA 0x38B0; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-1073741811___class_Valid_-1073741130__8dae85e85c45a28e(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B0U)));
    return target(p0);
}

// RVA 0x3908; ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_Initialize(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, const void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3908U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4040; ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4040U)));
    return target(self, p0);
}

// RVA 0x40B4; ?NumOutputs@CDXGIAdapter@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIAdapter_NumOutputs(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B4U)));
    return target(self, p0);
}

// RVA 0x4170; ?HasDDAClient@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4170U)));
    return target(self);
}

// RVA 0x41E8; ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetStretchSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E8U)));
    target(self, p0);
}

// RVA 0x4270; ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4270U)));
    return target(self);
}

// RVA 0x42F8; ?IsIFlipAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIFlipAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42F8U)));
    return target(self);
}

// RVA 0x4480; ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4480U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44C4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_6ea7817d8b94e45e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C4U)));
    return target(self);
}

// RVA 0x4520; ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4520U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4564; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____ddb42e2198b37b45(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4564U)));
    return target(p0);
}

// RVA 0x4740; ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckHardwareCompositionSupport(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4740U)));
    return target(self, p0);
}

// RVA 0x4890; ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4890U)));
    return target(self, p0, p1);
}

// RVA 0x4950; ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetHudSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4950U)));
    target(self, p0);
}

// RVA 0x49E0; ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E0U)));
    return target(self, p0, p1);
}

// RVA 0x4C00; ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C00U)));
    return target(self, p0);
}

// RVA 0x4E48; ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutputImpl(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E48U)));
    return target(self, p0, p1);
}

// RVA 0x5030; ?IsHwndUnderlying@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndUnderlying(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5030U)));
    return target(self);
}

// RVA 0x5050; ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIFactory@@@ATL@@PEAVCDXGIAdapter@@PEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetContainedOutputHwnd(void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5050U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5268; ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurfaceInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5268U)));
    return target(self, p0);
}

// RVA 0x5560; ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5560U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CC0; ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ConvertNTStatusToHResult(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CC0U)));
    return target(self, p0);
}

// RVA 0x5D90; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____bec54200b2aceff7(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D90U)));
    return target(p0);
}

// RVA 0x5DDC; ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDCU)));
    return target(self);
}

// RVA 0x5EE0; ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckExclusiveOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE0U)));
    return target(self);
}

// RVA 0x5F70; ?IsRemoteXddmOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsRemoteXddmOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F70U)));
    return target(self);
}

// RVA 0x5F90; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____23f350a7f6a67631(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F90U)));
    return target(p0);
}

// RVA 0x5FE0; ?GetAdapterHandle@CDXGIOutput@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetAdapterHandle(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE0U)));
    return target(self);
}

// RVA 0x60C8; ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCapsInternal(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6388; ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_DriverSupportsKernelOverlayCaps(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6388U)));
    return target(self);
}

// RVA 0x6434; ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsMPOAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6434U)));
    return target(self);
}

// RVA 0x64E0; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2147024809__f3d0f0ae2e8998b0(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64E0U)));
    return target(p0);
}

// RVA 0x6540; ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6540U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7200; ?HRESULTFromNTSTATUS@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HRESULTFromNTSTATUS(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7200U)));
    return target(p0);
}

// RVA 0x72C0; ?IsIndirectOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIndirectOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72C0U)));
    return target(self);
}

// RVA 0x72E0; ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_void__class_CDXGIOutput__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E0U)));
    return target(p0, p1, p2);
}

// RVA 0x7350; ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_ExplicitSynch(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7350U)));
    target(self, p0);
}

// RVA 0x7600; ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenDDAAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7600U)));
    return target(self);
}

// RVA 0x76A0; ??$IsFlipModel@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A0U)));
    return target(self);
}

// RVA 0x7710; ?IncrementPresentCount@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_IncrementPresentCount(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7710U)));
    target(self);
}

// RVA 0x7AD0; ?PresentImplCore@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEAUPresentResultActions@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImplCore(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xAAB0; ?ValidatePresent@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ValidatePresent(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, const void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAB0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xBA60; ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA60U)));
    return target(self, p0);
}

// RVA 0xBBE0; ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBE0U)));
    return target(self, p0);
}

// RVA 0xBE60; ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithKernel(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBE60U)));
    target(self, p0, p1);
}

// RVA 0xC0D0; ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_IsDesktopAccessible(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC0D0U)));
    return target(self, p0);
}

// RVA 0xC140; ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC140U)));
    return target(self, p0);
}

// RVA 0xC670; ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC670U)));
    return target(self, p0);
}

// RVA 0xC930; ?NTStatusToHResult@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_NTStatusToHResult(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC930U)));
    return target(p0);
}

// RVA 0xCC40; ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z; PDB internal.
inline void CModule_RecordJournalImpl(void* self, std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCC40U)));
    target(self, p0, p1, p2);
}

// RVA 0xD020; ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD020U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD3E0; ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD3E0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xD7E0; ?Present@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD7E0U)));
    return target(self, p0, p1);
}

// RVA 0xDC80; ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGISwapChain4__Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDC80U)));
    return target(self, p0, p1, p2);
}

// RVA 0xE0B0; ?PresentImpl@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImpl(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE0B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0xF090; ?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetMetaData(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF090U)));
    return target(self, p0, p1, p2);
}

// RVA 0xF10C; ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_HResultFromNT(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF10CU)));
    return target(p0);
}

// RVA 0xF180; ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF180U)));
    return target(self, p0, p1, p2);
}

// RVA 0xF250; ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF250U)));
    return target(self, p0, p1, p2);
}

// RVA 0xF31C; ?SetCurrentSwapchainBuffer@CD3D12Device@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetCurrentSwapchainBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF31CU)));
    target(self, p0);
}

// RVA 0xF3F0; ?UseProxyFlipCore@CDXGISwapChain@@AEBA_NPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlipCore(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF3F0U)));
    return target(self, p0);
}

// RVA 0xF510; ?IsWaitForQueuedPresentPending@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWaitForQueuedPresentPending(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF510U)));
    return target(self);
}

// RVA 0xF610; ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_RotateBackBufferIdentities(void* self, const void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF610U)));
    return target(self, p0, p1);
}

// RVA 0xF970; ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper__RotateBackBufferIdentities(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF970U)));
    return target(self, p0);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIDeviceInternal3__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UIDXGIFenceInternal@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIFenceInternal__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIIndirectSwapChain__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10020; ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGILightweightDevice__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10020U)));
    target(self);
}

// RVA 0x10050; ?UseProxyFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10050U)));
    return target(self);
}

// RVA 0x10184; ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_AutomaticUnsychronizedFlips(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10184U)));
    return target(self);
}

// RVA 0x10260; ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWindowedInternal(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10260U)));
    return target(self);
}

// RVA 0x10300; ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10300U)));
    return target(self);
}

// RVA 0x103A0; ?MaximizedWindowedModeFullscreenEnabled@@YA_NAEBUSAdapterDesc@@PEAVCDXGIFactory@@PEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedModeFullscreenEnabled(const void* p0, void* p1, const void* p2) {
    using Fn = bool (*)(const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x103A0U)));
    return target(p0, p1, p2);
}

// RVA 0x1065C; ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireNextIndirectBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1065CU)));
    return target(self);
}

// RVA 0x10784; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270523____aef8cb7b301dfbda(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10784U)));
    return target(p0);
}

// RVA 0x107B8; ?IsIndirectDisplay@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectDisplay(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107B8U)));
    return target(self);
}

// RVA 0x10800; ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitDirectFlip(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10800U)));
    target(self);
}

// RVA 0x10CC0; ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10CC0U)));
    return target(self);
}

// RVA 0x11164; ?InitializeSwapChainDeviceState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainDeviceState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11164U)));
    target(self);
}

// RVA 0x11218; ?BindToDwm@CDXGISwapChain@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_BindToDwm(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11218U)));
    return target(self);
}

// RVA 0x11940; ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_RetrieveKMTHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11940U)));
    return target(p0);
}

// RVA 0x11A0C; ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_CreateBuffers(void* self, void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A0CU)));
    target(self, p0, p1, p2);
}

// RVA 0x12A34; ?InitializeSwapChainBuffers@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainBuffers(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12A34U)));
    target(self, p0);
}

// RVA 0x12B50; ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z; PDB internal.
inline void CDXGISwapChain_CreateProxiesAndActivateFlip(void* self, const void* p0, bool p1, bool p2) {
    using Fn = void (*)(void*, const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12B50U)));
    target(self, p0, p1, p2);
}

// RVA 0x12E60; ?FinalConstruct@CDXGISwapChainApplicationClass@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainApplicationClass_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12E60U)));
    target(self, p0);
}

// RVA 0x12EC8; ?InitializeSwapChainWindowState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainWindowState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12EC8U)));
    target(self);
}

// RVA 0x13038; ?RegisterSwapChainInGlobalModule@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterSwapChainInGlobalModule(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13038U)));
    target(self);
}

// RVA 0x13084; ?InitializeSwapChainCompositionState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainCompositionState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13084U)));
    target(self);
}

// RVA 0x130DC; ?InitializeSwapChainState@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainState(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x130DCU)));
    target(self, p0);
}

// RVA 0x13960; ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13960U)));
    return target(self, p0);
}

// RVA 0x13AA8; ?IsCrossAdapterResourceSupported@CDXGISwapChainWrapper@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChainWrapper_IsCrossAdapterResourceSupported(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13AA8U)));
    return target(self);
}

// RVA 0x13B0C; ?InitBuiltInEffects@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBuiltInEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13B0CU)));
    target(self);
}

// RVA 0x13BD8; ?InitEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13BD8U)));
    target(self);
}

// RVA 0x149E8; ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x149E8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x15418; ?ThrowFailure@@YAXJ@Z; PDB internal.
inline void global_ThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15418U)));
    target(p0);
}

// RVA 0x15818; ??4?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAAPEAUID3D12CommandQueue@@AEBV01@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12CommandQueue__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15818U)));
    return target(self, p0);
}

// RVA 0x15970; ?_InternalQueryInterface@CDXGISwapChainApplicationClass@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15970U)));
    return target(self, p0, p1);
}

// RVA 0x16340; ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16340U)));
    target(self);
}

// RVA 0x16340; ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16340U)));
    target(self);
}

// RVA 0x164D4; ?ConstructSwapChain@CDXGISwapChainDWMLegacy@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainDWMLegacy_ConstructSwapChain(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x164D4U)));
    target(self, p0);
}

// RVA 0x16550; ?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16550U)));
    return target(self, p0, p1);
}

// RVA 0x165B4; ?_InternalQueryInterface@CDXGIOutput@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x165B4U)));
    return target(self, p0, p1);
}

// RVA 0x166E0; ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x166E0U)));
    return target(self, p0, p1);
}

// RVA 0x166E0; ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x166E0U)));
    return target(self, p0, p1);
}

// RVA 0x16800; ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_InlineIsEqualUnknown(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16800U)));
    return target(self, p0);
}

// RVA 0x16830; ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlInternalQueryInterface(void* self, void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16830U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x16CF0; ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16CF0U)));
    target(self, p0);
}

// RVA 0x16F10; ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16F10U)));
    return target(self, p0);
}

// RVA 0x16FE0; ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FE0U)));
    return target(self, p0, p1);
}

// RVA 0x173D8; ?IsMultiSession0@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsMultiSession0() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x173D8U)));
    return target();
}

// RVA 0x175C0; ?IsFullscreenStyle@CDXGISwapChain@@IEAA_NJJ@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenStyle(void* self, std::int32_t p0, std::int32_t p1) {
    using Fn = bool (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x175C0U)));
    return target(self, p0, p1);
}

// RVA 0x175E4; ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z; PDB internal.
inline void CDXGISwapChain_MakeWindowAssociation(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x175E4U)));
    target(self, p0);
}

// RVA 0x176D0; ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdatePrintScreenHandling(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x176D0U)));
    target(self);
}

// RVA 0x177F0; ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z; PDB internal.
inline void CDXGIOutput_ReleaseOwnershipImpl(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x177F0U)));
    target(self, p0);
}

// RVA 0x17A4C; ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z; PDB internal.
[[nodiscard]] inline void* CComPtrEx_class_CDXGIOutput__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17A4CU)));
    return target(self, p0);
}

// RVA 0x17AA4; ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeDwm(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17AA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17B68; ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPrepWin32Sentinel_PrepUser(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17B68U)));
    return target(self, p0, p1);
}

// RVA 0x17D84; ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z; PDB internal.
[[nodiscard]] inline bool global_ApplyHighDPIAwareShim(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17D84U)));
    return target(p0);
}

// RVA 0x17EE4; ?ChooseAndAddRefTargetOutput@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEAPEAV2@@Z; PDB internal.
inline void CDXGISwapChain_ChooseAndAddRefTargetOutput(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17EE4U)));
    target(self, p0, p1);
}

// RVA 0x17FD0; ?IsMaximizedWindowedUpgradesEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedUpgradesEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17FD0U)));
    return target(self);
}

// RVA 0x18030; ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFocusProxyWindow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18030U)));
    target(self);
}

// RVA 0x18254; ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18254U)));
    return target(self, p0, p1);
}

// RVA 0x18A04; ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18A04U)));
    return target(self, p0);
}

// RVA 0x18FF4; ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z; PDB internal.
inline void CDXGISwapChain_ResizeWindow(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18FF4U)));
    target(self, p0, p1);
}

// RVA 0x1927C; ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z; PDB internal.
inline void CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, std::uint32_t p4, bool p5, void* p6) {
    using Fn = void (*)(void*, void*, const void*, void*, std::uint32_t, std::uint32_t, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1927CU)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1974C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@V?$Valid@$0MABOADDJ@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____43979bc0129c1658(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1974CU)));
    return target(p0);
}

// RVA 0x197A8; ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_CreateDriverCompatiblePrimary(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, const void* p6) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x197A8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x19CD0; ??$IsSequential@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CD0U)));
    return target(self);
}

// RVA 0x19CF4; ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateAdditionalBackBuffer(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CF4U)));
    target(self, p0);
}

// RVA 0x19E98; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____51483292643d85a4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E98U)));
    return target(p0);
}

// RVA 0x1A08C; ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenObjects(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, const void* p4) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A08CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1A768; ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseHybridFSSurfaces(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A768U)));
    target(self);
}

// RVA 0x1AD54; ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeImpl(void* self, const void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AD54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1B600; ?GetDescImplFromGDI@CDXGIOutput@@AEAAXAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
inline void CDXGIOutput_GetDescImplFromGDI(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B600U)));
    target(self, p0, p1);
}

// RVA 0x1B7C0; ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z; PE export.
inline void global_ApplyCompatResolutionQuirking(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B7C0U)));
    target(p0, p1);
}

// RVA 0x1BB94; ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktop(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB94U)));
    target(self, p0, p1);
}

// RVA 0x1BCA4; ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z; PDB internal.
[[nodiscard]] inline bool global_ValidModeDesc(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = bool (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCA4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1C570; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270524____c4dcc31ed7003331(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C570U)));
    return target(p0);
}

// RVA 0x1C714; ?IsBlockedOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsBlockedOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C714U)));
    return target(self);
}

// RVA 0x1C738; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____7a9e1fbf806af1ac(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C738U)));
    return target(p0);
}

// RVA 0x1C8C0; ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C8C0U)));
    return target(self, p0, p1);
}

// RVA 0x1DB58; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DB58U)));
    target(p0);
}

// RVA 0x1E640; ?ProcessVideoMemoryReporting@@YAXP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZIPEAU_D3DKMT_SEGMENTSIZEINFO@@@Z; PDB internal.
inline void global_ProcessVideoMemoryReporting(void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E640U)));
    target(p0, p1, p2);
}

// RVA 0x1E720; ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E720U)));
    return target(self, p0, p1);
}

// RVA 0x1E864; ?CreateWindowedProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E864U)));
    target(self, p0);
}

// RVA 0x1ECB8; ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetPrimaryDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ECB8U)));
    target(self, p0);
}

// RVA 0x1ED1C; ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetBufferDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED1CU)));
    target(self, p0);
}

// RVA 0x1ED70; ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED70U)));
    target(self, p0);
}

// RVA 0x1ED70; ?AddUse@?$unique_usecntptr@UIDXGIResource@@@@AEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIResource__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED70U)));
    target(self, p0);
}

// RVA 0x1EDD0; ?Init@StereoModuleData@@QEAAXPEA_N0@Z; PDB internal.
inline void StereoModuleData_Init(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EDD0U)));
    target(self, p0, p1);
}

// RVA 0x1EF14; ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_DllMainInt(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EF14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1F480; ?Register@CDXGITelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGITelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F480U)));
    return target(self);
}

// RVA 0x1F4B0; ?Register@CTelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F4B0U)));
    return target(self);
}

// RVA 0x1F618; ?DeInit@AdapterEnumModuleData@@QEAAXXZ; PDB internal.
inline void AdapterEnumModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F618U)));
    target(self);
}

// RVA 0x1F754; ?DeInit@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F754U)));
    target(self);
}

// RVA 0x1F808; ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ; PDB internal.
inline void CDXGIMutexInSeparateThread_DestroyMutex(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F808U)));
    target(self);
}

// RVA 0x1FB34; ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitCrossAdapterFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FB34U)));
    return target(self, p0);
}

// RVA 0x1FC3C; ?GetCrossAdapterFenceFlags@CDXGISwapChain@@AEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCrossAdapterFenceFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FC3CU)));
    return target(self);
}

// RVA 0x1FCB8; ?CreateWindowedProxyWorker@CDXGISwapChain@@IEAAXPEBIIAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxyWorker(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FCB8U)));
    target(self, p0, p1, p2);
}

// RVA 0x1FEEC; ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateProxyFlipHelper(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, void* p6, const void* p7, void* p8, bool p9, bool p10) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FEECU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x203D0; ?DestroyWindowedProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyWindowedProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203D0U)));
    target(self);
}

// RVA 0x204D0; ?ReleaseRedirectionSurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseRedirectionSurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204D0U)));
    target(self);
}

// RVA 0x20580; ??4?$unique_usecntptr@UIDXGIResource@@@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* unique_usecntptr_struct_IDXGIResource__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20580U)));
    return target(self, p0);
}

// RVA 0x205DC; ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIFenceInternal__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x205DCU)));
    target(self, p0);
}

// RVA 0x205DC; ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIResource__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x205DCU)));
    target(self, p0);
}

// RVA 0x20674; ?GetStereoConfigDefaultValue@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetStereoConfigDefaultValue() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20674U)));
    return target();
}

// RVA 0x20A10; ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20A10U)));
    return target(self, p0, p1);
}

// RVA 0x20BBC; ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HardwareContentProtectionTeardownModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20BBCU)));
    return target(self);
}

// RVA 0x20DA4; ?Dupe@NotificationRecord@NotificationRegistry@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Dupe(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DA4U)));
    return target(self);
}

// RVA 0x20F70; ?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterAdaptersChangedEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20F70U)));
    return target(self, p0, p1);
}

// RVA 0x21000; ?Init@AdapterEnumModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t AdapterEnumModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21000U)));
    return target(self);
}

// RVA 0x21520; ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21520U)));
    return target(self);
}

// RVA 0x216B0; ?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_UnregisterAdaptersChangedEvent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x216B0U)));
    return target(self, p0);
}

// RVA 0x21714; ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterEvent(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21714U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21918; ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CrossAdapterFence_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21918U)));
    target(self);
}

// RVA 0x2198C; ?Close@SafeHANDLE@@QEAAXXZ; PDB internal.
inline void SafeHANDLE_Close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2198CU)));
    target(self);
}

// RVA 0x219BC; ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x219BCU)));
    target(self, p0);
}

// RVA 0x21A5C; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21A5CU)));
    target(self);
}

// RVA 0x21ADC; ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_NAEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_InsertNotificationRecord(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21ADCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x21BD0; ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BD0U)));
    return target(self, p0, p1);
}

// RVA 0x21CC0; ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLazyModule_InsertSwapChain(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21CC0U)));
    return target(self, p0);
}

// RVA 0x21D90; ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CLazyModule_BlitOcclusionWarn(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D90U)));
    target(self, p0);
}

// RVA 0x21DDC; ?Init@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_Init(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DDCU)));
    target(self);
}

// RVA 0x22070; ?ClearAllDetours@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearAllDetours(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22070U)));
    return target(self);
}

// RVA 0x225B0; ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x225B0U)));
    target(self, p0);
}

// RVA 0x22620; ?Unregister@NotificationRegistry@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_Unregister(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22620U)));
    return target(self, p0);
}

// RVA 0x22700; ?Attach@?$CComPtrBase@VCDXGISwapChain@@@ATL@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CComPtrBase_class_CDXGISwapChain__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22700U)));
    target(self, p0);
}

// RVA 0x2273C; ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChain(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2273CU)));
    return target(self, p0);
}

// RVA 0x227FC; ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComQIPtrAssign(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x227FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x229EC; ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z; PDB internal.
inline void CAtlComModule_ExecuteObjectMain(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x229ECU)));
    target(self, p0);
}

// RVA 0x23060; ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IUnknown__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23060U)));
    return target(self, p0);
}

// RVA 0x230F0; ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl2(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x230F0U)));
    return target(p0, p1, p2);
}

// RVA 0x23220; ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23220U)));
    return target(p0, p1);
}

// RVA 0x2340C; ??$BinaryCompatValue@$0BF@@@YA_NAEAY0BF@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_21(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2340CU)));
    return target(p0, p1, p2);
}

// RVA 0x2340C; ??$BinaryCompatValue@$0BK@@@YA_NAEAY0BK@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_26(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2340CU)));
    return target(p0, p1, p2);
}

// RVA 0x2340C; ??$BinaryCompatValue@$0BM@@@YA_NAEAY0BM@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_28(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2340CU)));
    return target(p0, p1, p2);
}

// RVA 0x2340C; ??$BinaryCompatValue@$0BN@@@YA_NAEAY0BN@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_29(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2340CU)));
    return target(p0, p1, p2);
}

// RVA 0x234DC; ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_DoesProcessHaveAnyAdapterBlockList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x234DCU)));
    return target();
}

// RVA 0x23504; ??$BinaryCompatValue@$0BE@@@YA_NAEAY0BE@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_20(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23504U)));
    return target(p0, p1, p2);
}

// RVA 0x23504; ??$BinaryCompatValue@$0BG@@@YA_NAEAY0BG@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_22(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23504U)));
    return target(p0, p1, p2);
}

// RVA 0x23524; ??$BinaryCompatValue@$0BP@@@YA_NAEAY0BP@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_31(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23524U)));
    return target(p0, p1, p2);
}

// RVA 0x238FC; ?NotifyAll@NotificationRegistry@@QEBAXXZ; PDB internal.
inline void NotificationRegistry_NotifyAll(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x238FCU)));
    target(self);
}

// RVA 0x239E4; ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Notify(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x239E4U)));
    return target(self);
}

// RVA 0x23A90; ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl1(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23A90U)));
    return target(p0, p1);
}

// RVA 0x23B18; ?IsDwmVailSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDwmVailSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23B18U)));
    return target(self);
}

// RVA 0x23B60; ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryImpl(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23B60U)));
    return target(p0, p1);
}

// RVA 0x23D40; ?IsProcessDWM@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsProcessDWM() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23D40U)));
    return target();
}

// RVA 0x23DFC; ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23DFCU)));
    return target(p0);
}

// RVA 0x23EC0; ?Initialize@CDXGIFactory@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_Initialize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23EC0U)));
    return target(self, p0);
}

// RVA 0x243FC; ?Init@CComCriticalSection@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCriticalSection_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x243FCU)));
    return target(self);
}

// RVA 0x2442C; ?FinalConstruct@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2442CU)));
    return target(self);
}

// RVA 0x245CC; ?CompatValueImpl@@YAHPEBDPEA_K_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompatValueImpl(const void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(const void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x245CCU)));
    return target(p0, p1, p2);
}

// RVA 0x246A0; ?CompatValue@@YAHPEBDPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatValue(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x246A0U)));
    return target(p0, p1);
}

// RVA 0x24840; ?CompatString@@YAHPEBDPEA_KPEAD_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatString(const void* p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24840U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x24BCC; ?Lock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCritSecLock_class_ATL__CComCriticalSection__Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24BCCU)));
    return target(self);
}

// RVA 0x24CB4; ?IsModernApp@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsModernApp() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CB4U)));
    return target();
}

// RVA 0x24DA0; ?IsHdrEnabled@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsHdrEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24DA0U)));
    return target(self);
}

// RVA 0x24E70; ?GetPathId@CDXGIOutput@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetPathId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24E70U)));
    return target(self);
}

// RVA 0x25420; ?SampleAdapters@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdapters(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25420U)));
    return target(self);
}

// RVA 0x26400; ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x26730; ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAdapterAndSourceInfo(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26730U)));
    return target(p0);
}

// RVA 0x267E0; ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIBaseAdapter_InternalGetAdapterDesc(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x267E0U)));
    return target(self);
}

// RVA 0x26810; ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26810U)));
    return target(self, p0);
}

// RVA 0x26DF8; ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdaptersWorker(void* self, const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26DF8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x27564; ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterBlocked(void* self, const void* p0, void* p1) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27564U)));
    return target(self, p0, p1);
}

// RVA 0x276BC; ?IsRemoteDeviceUsingXddmOutputs@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDeviceUsingXddmOutputs() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x276BCU)));
    return target();
}

// RVA 0x28140; ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@Z@Z; PDB internal.
inline void SAdapterDesc_FillInDesc(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28140U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x288E8; ?IsRemoteDevice@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDevice() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x288E8U)));
    return target();
}

// RVA 0x28984; ?DXGIThrowFailure@@YAXJ@Z; PDB internal.
inline void global_DXGIThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28984U)));
    target(p0);
}

// RVA 0x289C4; ?EnumAdapterImpl@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter1@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapterImpl(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x289C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x28C68; ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28C68U)));
    return target(p0);
}

// RVA 0x28CF0; ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28CF0U)));
    return target(self, p0, p1);
}

// RVA 0x28E48; ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputsImpl(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28E48U)));
    return target(self, p0, p1, p2);
}

// RVA 0x29278; ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29278U)));
    return target(p0);
}

// RVA 0x2A0A8; ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z; PDB internal.
inline void CDXGIAdapter_SetOrdinalAndTakeRef(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A0A8U)));
    target(self, p0, p1, p2);
}

// RVA 0x2A488; ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_TakeRef(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A488U)));
    target(self, p0, p1);
}

// RVA 0x2AA8C; ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_LoadThunks(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AA8CU)));
    return target(self);
}

// RVA 0x2B944; ?OpenAdapter@CDXGIAdapter@@IEAAXXZ; PDB internal.
inline void CDXGIAdapter_OpenAdapter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B944U)));
    target(self);
}

// RVA 0x2C630; ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C630U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2C9E0; ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z; PDB internal.
inline void CDXGIFactory_CreateSwapChainValidate(void* self, void* p0, void* p1, void* p2, bool p3, void* p4) {
    using Fn = void (*)(void*, void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C9E0U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2D0F0; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D0F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2D454; ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D454U)));
    return target(p0, p1, p2);
}

// RVA 0x2D4D0; ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_InsertSwapChain(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D4D0U)));
    target(self, p0);
}

// RVA 0x2D8F8; ?CreateInstance@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D8F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2D9D4; ?Set@CPrivateData@@IEAAXPEBXII@Z; PDB internal.
inline void CPrivateData_Set(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D9D4U)));
    target(self, p0, p1, p2);
}

// RVA 0x2DA70; ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA70U)));
    return target(self, p0, p1);
}

// RVA 0x2DB50; ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2DB70; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2DB8C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2DE60; ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DE60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2E044; ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ValidateSwapChainSource(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E044U)));
    return target(self, p0, p1);
}

// RVA 0x2E30C; ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E30CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2F360; ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F360U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2F4E0; ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F4E0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2F660; ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F660U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2F8B8; ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F8B8U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2FA7C; ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FA7CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2FBF4; ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwndImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FBF4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2FED0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FED0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x300C8; ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMImpl(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x300C8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x301E8; ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z; PDB internal.
[[nodiscard]] inline bool global_FindAppRegKey(const void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5) {
    using Fn = bool (*)(const void*, void*, void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x301E8U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x30C80; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain_2(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30C80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x31020; ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31020U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3118C; ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3118CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x313F0; ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ComposePartialPresentation(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, const void* p4, const void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x313F0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x32080; ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z; PDB internal.
inline void CDXGISwapChain_BltRegion(void* self, void* p0, void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32080U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x322E0; ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHRGN_Combine(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x322E0U)));
    return target(self, p0, p1);
}

// RVA 0x32340; ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline void* AutoHRGN_Set(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32340U)));
    return target(self, p0);
}

// RVA 0x32400; ?WaitForVBlank@CDXGIOutput@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32400U)));
    return target(self);
}

// RVA 0x32550; ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32550U)));
    return target(self, p0);
}

// RVA 0x32940; ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsYUVSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32940U)));
    return target(self);
}

// RVA 0x32994; ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline bool global_isfinitematrix(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32994U)));
    return target(p0);
}

// RVA 0x32AD0; ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32AD0U)));
    return target(self, p0);
}

// RVA 0x32D30; ?SendStatusTelemetry@CDXGISwapChain@@IEBAX_N@Z; PDB internal.
inline void CDXGISwapChain_SendStatusTelemetry(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32D30U)));
    target(self, p0);
}

// RVA 0x32FB4; ?LogSwapChainStatus@CDXGITelemetryHelper@@QEAAXAEBUSwapChainStatus@1@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSwapChainStatus(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32FB4U)));
    target(self, p0);
}

// RVA 0x331D0; ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x331D0U)));
    return target(self, p0);
}

// RVA 0x33470; ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33470U)));
    return target(self, p0);
}

// RVA 0x334F0; ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x334F0U)));
    return target(self, p0);
}

// RVA 0x33630; ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33630U)));
    return target(self, p0);
}

// RVA 0x33760; ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z; PDB internal.
[[nodiscard]] inline bool global_IsRectInSize(const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = bool (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33760U)));
    return target(p0, p1, p2);
}

// RVA 0x337D0; ?SetDestSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x337D0U)));
    return target(self, p0, p1);
}

// RVA 0x338F0; ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x338F0U)));
    return target(self, p0, p1);
}

// RVA 0x33A20; ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33A20U)));
    return target(self, p0);
}

// RVA 0x33D00; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_NoOp__class_NoOp___bddf6ed4ca9408fd(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33D00U)));
    return target(p0);
}

// RVA 0x33DDC; ?LogSetFullscreenState@CDXGITelemetryHelper@@QEAAXPEBVCDXGISwapChain@@AEBU_LUID@@_NAEBUSetFullscreenStateTelemetryInfo@@AEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetFullscreenState(void* self, const void* p0, const void* p1, bool p2, const void* p3, const void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, const void*, const void*, bool, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33DDCU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x33F58; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8f98036642fdab12(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F58U)));
    return target(self);
}

// RVA 0x33F8C; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2005270494__4fd5ef415ea0248c(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F8CU)));
    return target(p0);
}

// RVA 0x34258; ?LogDeviceRemovalSupportStatus@CDXGITelemetryHelper@@QEAAX_NJ@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDeviceRemovalSupportStatus(void* self, bool p0, std::int32_t p1) {
    using Fn = void (*)(void*, bool, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34258U)));
    target(self, p0, p1);
}

// RVA 0x34304; ?LogSetMaximumFrameLatency@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@II@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetMaximumFrameLatency(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34304U)));
    target(self, p0, p1, p2);
}

// RVA 0x34700; ?IsEnabled@?$CTelemetryThrottler@$01@@QEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CTelemetryThrottler_2__IsEnabled(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34700U)));
    return target(self, p0);
}

// RVA 0x356A8; ?LogDXGI2FactoryCreateAttempt@CDXGITelemetryHelper@@QEAAXI@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDXGI2FactoryCreateAttempt(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356A8U)));
    target(self, p0);
}

// RVA 0x358C0; ?Release@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x358C0U)));
    return target(self);
}

// RVA 0x35920; ?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35920U)));
    return target(self);
}

// RVA 0x35AD0; ?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35AD0U)));
    return target(self);
}

// RVA 0x35AD0; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35AD0U)));
    return target(self);
}

// RVA 0x35B00; ?Delete@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B00U)));
    target(p0);
}

// RVA 0x35B00; ?Delete@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B00U)));
    target(p0);
}

// RVA 0x35B30; ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B30U)));
    return target(self, p0, p1);
}

// RVA 0x35C90; ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ; PDB internal.
inline void ObjectLock_Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C90U)));
    target(self);
}

// RVA 0x35CD0; ?AddRef@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35CD0U)));
    return target(self);
}

// RVA 0x35D30; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35D30U)));
    return target(p0, p1);
}

// RVA 0x35DA0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35F50; ?ReleaseLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F50U)));
    target(self);
}

// RVA 0x35F80; ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F80U)));
    return target(self, p0, p1);
}

// RVA 0x36130; ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z; PDB internal.
inline void CDXGISwapChain_ConvertToKMT(const void* p0, void* p1) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36130U)));
    target(p0, p1);
}

// RVA 0x36220; ?PrepareFlipCustomDuration@CDXGISwapChain@@IEAAXPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEAU_D3DKMT_FLIPMODEL_PRESENTHISTORYTOKEN@@@Z; PDB internal.
inline void CDXGISwapChain_PrepareFlipCustomDuration(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36220U)));
    target(self, p0, p1, p2);
}

// RVA 0x36810; ?TakeLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36810U)));
    target(self);
}

// RVA 0x36960; ?CheckFlipRedirected@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_CheckFlipRedirected(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36960U)));
    target(self);
}

// RVA 0x36A10; ?PresentFullscreenFlip@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@0IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentFullscreenFlip(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36A10U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x36C58; ?PrepareWindowedBltCrossAdapterSurface@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareWindowedBltCrossAdapterSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36C58U)));
    return target(self);
}

// RVA 0x36F34; ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipHybridPrimary(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36F34U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x37380; ?IsVariableRefreshRateOverrideEligible@CDXGISwapChain@@IEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsVariableRefreshRateOverrideEligible(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37380U)));
    return target(self, p0);
}

// RVA 0x373B0; ?IsOutputVariableRefreshRate@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsOutputVariableRefreshRate(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x373B0U)));
    return target(self);
}

// RVA 0x37464; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____9fdf827d633f777f(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37464U)));
    return target(p0);
}

// RVA 0x37510; ?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37510U)));
    return target(self);
}

// RVA 0x37550; ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_SetPreviousBackBufferInitialized(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37550U)));
    target(self, p0);
}

// RVA 0x375F0; ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x375F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x37AC0; ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJPEAUIDXGIDeviceInternal3@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH22@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37AC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x38470; ?ShouldActivateGraphicsPerformanceMonitor@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_ShouldActivateGraphicsPerformanceMonitor(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38470U)));
    return target(self);
}

// RVA 0x384B0; ?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x384B0U)));
    return target(self);
}

// RVA 0x38520; ?IsCurrent@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38520U)));
    return target(self);
}

// RVA 0x385C0; ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_ConvertInvalidPresentCountToZero(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x385C0U)));
    return target(self, p0);
}

// RVA 0x385F0; ?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x385F0U)));
    return target(self, p0);
}

// RVA 0x38658; ?InitializeSwapChainCreationStateFullScreen@CDXGISwapChain@@QEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitializeSwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38658U)));
    return target(self, p0);
}

// RVA 0x38DB0; ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38DB0U)));
    return target(self, p0, p1);
}

// RVA 0x38FC0; ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38FC0U)));
    return target(self, p0, p1);
}

// RVA 0x39D00; ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39D00U)));
    return target(self);
}

// RVA 0x39D80; ?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39D80U)));
    return target(self);
}

// RVA 0x39DF0; ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39DF0U)));
    return target(self, p0);
}

// RVA 0x39F50; ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F50U)));
    return target(self, p0);
}

// RVA 0x39F80; ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F80U)));
    return target(self, p0);
}

// RVA 0x39FC0; ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39FC0U)));
    return target(self, p0);
}

// RVA 0x3B15C; ?GetCASOTelemetry@CDXGISwapChain@@QEBAXPEAW4HYBRID_DFLIP_MODE@@PEAHPEAIPEAW4CASO_FALLBACK_REASON@@@Z; PDB internal.
inline void CDXGISwapChain_GetCASOTelemetry(const void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B15CU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x3B210; ?GetAdapterDescByLuid@CDXGIFactory@@QEBAPEBUSAdapterDesc@@AEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline const void* CDXGIFactory_GetAdapterDescByLuid(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B210U)));
    return target(self, p0);
}

// RVA 0x3B2C8; ?IsCrossAdapterScanOutEligible@CDXGISwapChain@@QEBA_NPEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCrossAdapterScanOutEligible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B2C8U)));
    return target(self, p0);
}

// RVA 0x3B300; ?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B300U)));
    return target(self, p0);
}

// RVA 0x3BEA0; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEA0U)));
    target(p0);
}

// RVA 0x3BED0; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BED0U)));
    target(p0);
}

// RVA 0x3C020; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C020U)));
    target(p0, p1, p2);
}

// RVA 0x3C76C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C76CU)));
    return target();
}

// RVA 0x3F860; ?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F860U)));
    return target(self, p0);
}

// RVA 0x3F880; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F880U)));
    target(self);
}

// RVA 0x3F8A0; ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_TransitionBackBuffer0ForProtection(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F8A0U)));
    return target(self);
}

// RVA 0x3FBC4; ?FinalRelease@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FBC4U)));
    target(self);
}

// RVA 0x3FD98; ?RemoveObjectFromDebug@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@IEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__RemoveObjectFromDebug(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD98U)));
    target(self);
}

// RVA 0x3FE5C; ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIBaseAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FE5CU)));
    target(self);
}

// RVA 0x40034; ?Destroy@CDestructionNotifier@@QEAAXXZ; PDB internal.
inline void CDestructionNotifier_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40034U)));
    target(self);
}

// RVA 0x400F4; ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_RecreateWindowedBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x400F4U)));
    target(self);
}

// RVA 0x4059C; ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyPrimarySurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4059CU)));
    target(self);
}

// RVA 0x405EC; ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_DestroyOwnedBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x405ECU)));
    target(p0);
}

// RVA 0x40650; ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z; PDB internal.
inline void CDXGISwapChainWrapper_Blt(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40650U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x4077C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147467263____57990cea927f39d4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4077CU)));
    return target(p0);
}

// RVA 0x407D0; ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x407D0U)));
    target(self);
}

// RVA 0x407EC; ?UseHybridCrossAdapterDirectFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseHybridCrossAdapterDirectFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x407ECU)));
    return target(self);
}

// RVA 0x40814; ??$IsSequential@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40814U)));
    return target(self);
}

// RVA 0x40838; ?GetOutputWindowForBind@CDXGISwapChain@@QEBAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetOutputWindowForBind(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40838U)));
    return target(self);
}

// RVA 0x40870; ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40870U)));
    return target(self);
}

// RVA 0x408A0; ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408A0U)));
    return target(self);
}

// RVA 0x408D0; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408D0U)));
    target(self);
}

// RVA 0x408D0; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408D0U)));
    target(self);
}

// RVA 0x408EC; ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareIndirectPresent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x408ECU)));
    return target(self, p0);
}

// RVA 0x40A58; ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetupIndirectSwapChain(void* self, std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40A58U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40DE0; ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40DE0U)));
    return target(self, p0, p1);
}

// RVA 0x40F70; ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F70U)));
    return target(self);
}

// RVA 0x40FE4; ?GetAdapterKernelHandle@CD3D12Device@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetAdapterKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40FE4U)));
    return target(self, p0);
}

// RVA 0x412C0; ?GetBaseAdapter@CD3D12Device@@AEAAJAEAV?$CComPtr@UIDXGIAdapter@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetBaseAdapter(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412C0U)));
    return target(self, p0);
}

// RVA 0x41324; ?SetHybridCrossAdapterFlip@CDXGISwapChain@@AEAAJ_NAEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHybridCrossAdapterFlip(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41324U)));
    return target(self, p0, p1);
}

// RVA 0x417DC; ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComPtrAssign(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x417DCU)));
    return target(self, p0, p1);
}

// RVA 0x418F8; ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x418F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x419A0; ?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x419A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x41A20; ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A20U)));
    return target(self, p0);
}

// RVA 0x446A0; ?TakeLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x446A0U)));
    target(self);
}

// RVA 0x44774; ?RemoveFactory@CModule@@QEAAXPEAVCDXGIFactory@@AEA_N@Z; PDB internal.
inline void CModule_RemoveFactory(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44774U)));
    target(self, p0, p1);
}

// RVA 0x44A7C; ?CheckPowerState@CDXGIOutput@@QEAAJPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckPowerState(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A7CU)));
    return target(self, p0);
}

// RVA 0x44B80; ?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44B80U)));
    return target(self);
}

// RVA 0x44E10; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44E10U)));
    return target(self, p0);
}

// RVA 0x458A0; ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_SynchronizeCurrentDisplayProperties(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458A0U)));
    target(self);
}

// RVA 0x45AF0; ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45AF0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x45C90; ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C90U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x45DBC; ?_InternalQueryInterface@CD3D12Resource@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45DBCU)));
    return target(self, p0, p1);
}

// RVA 0x45FD0; ?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45FD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x46224; ?FinalRelease@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46224U)));
    target(self);
}

// RVA 0x46390; ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46390U)));
    return target(self, p0, p1);
}

// RVA 0x4A71C; ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyFlipBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A71CU)));
    return target(self);
}

// RVA 0x4A788; ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowTransparent(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A788U)));
    return target(p0, p1);
}

// RVA 0x4A880; ?IsWindowCloaked@@YAHPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowCloaked(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A880U)));
    return target(p0);
}

// RVA 0x4A8E4; ?ProxyBuffer@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyBuffer(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A8E4U)));
    return target(self);
}

// RVA 0x4A970; ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A970U)));
    return target(self, p0);
}

// RVA 0x4A9E0; ?GetDescImpl@CDXGIOutput@@AEAAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDescImpl(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9E0U)));
    return target(self, p0, p1);
}

// RVA 0x4AB40; ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB40U)));
    return target(self);
}

// RVA 0x4ABB4; ?IsMaximizedWindowedSwapEffectTransitionEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedSwapEffectTransitionEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ABB4U)));
    return target(self);
}

// RVA 0x4ABF0; ?MaximizedWindowedSwapEffectTransitionEnabled@@YA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedSwapEffectTransitionEnabled(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ABF0U)));
    return target(p0);
}

// RVA 0x4AC20; ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CModule_MaximizedWindowedSwapEffectTransition(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AC20U)));
    return target(self, p0);
}

// RVA 0x4AC4C; ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_TransformDirtyRegions(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AC4CU)));
    target(self, p0, p1);
}

// RVA 0x4ADB0; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ADB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4AF04; ?Retrieve@CPrivateData@@QEBAXPEAX@Z; PDB internal.
inline void CPrivateData_Retrieve(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF04U)));
    target(self, p0);
}

// RVA 0x4AF60; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF60U)));
    return target();
}

// RVA 0x4AF70; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_7ec2360c680c72fd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AF70U)));
    return target(self);
}

// RVA 0x4AFC0; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AFC0U)));
    return target();
}

// RVA 0x4AFD0; ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AFD0U)));
    target(self, p0);
}

// RVA 0x4B040; ?InsertImplicitSync@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B040U)));
    return target(self);
}

// RVA 0x4B1E8; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B1E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4B38C; ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CDXGIAdapter_RemoveOutput(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B38CU)));
    target(self, p0);
}

// RVA 0x4B470; ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_2__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B470U)));
    return target(self, p0, p1);
}

// RVA 0x4B510; ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B510U)));
    target(self, p0);
}

// RVA 0x4B580; ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B580U)));
    return target(self);
}

// RVA 0x4B600; ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B600U)));
    return target(self);
}

// RVA 0x4B7E0; ?_GetEntries@CDXGISwapChain@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGISwapChain__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7E0U)));
    return target();
}

// RVA 0x4B7F0; ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7F0U)));
    return target(self);
}

// RVA 0x4B9E8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0IABOAAAA@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____1533040e122aba39(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B9E8U)));
    return target(p0);
}

// RVA 0x4BA40; ?ReleaseLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA40U)));
    target(self);
}

// RVA 0x4BA58; ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z; PDB internal.
inline void CDXGISwapChain_GetFullscreenStateNonInvasive(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA58U)));
    target(self, p0);
}

// RVA 0x4BA90; ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BA90U)));
    return target(self);
}

// RVA 0x4BB70; ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB70U)));
    return target(self);
}

// RVA 0x4BB94; ?ETWWrite@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB94U)));
    target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4E0; ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4E0U)));
    return target(self);
}

// RVA 0x4C4F4; ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDWMPlane(const void* self, std::uint32_t p0) {
    using Fn = bool (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4F4U)));
    return target(self, p0);
}

// RVA 0x4C520; ?TakeLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C520U)));
    target(self);
}

// RVA 0x4C538; ??4?$CComPtr@UID3D12Fence@@@ATL@@QEAAPEAUID3D12Fence@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12Fence__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C538U)));
    return target(self, p0);
}

// RVA 0x4C660; ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C660U)));
    return target(self, p0, p1);
}

// RVA 0x4C850; ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C850U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4C920; ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationModeImpl(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C920U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4D038; ?IsDriverUpdateInProgress@CDXGIBaseAdapter@@QEAAJAEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_IsDriverUpdateInProgress(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D038U)));
    return target(self, p0);
}

// RVA 0x4D0C0; ?RecordHRESULTAlwaysLongWideMessage@@YAJJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULTAlwaysLongWideMessage(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0C0U)));
    return target(p0, p1);
}

// RVA 0x4D1F0; ?RecordHRESULTAlways@@YAXJPEBD0H@Z; PDB internal.
inline void global_RecordHRESULTAlways(std::int32_t p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(std::int32_t, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D1F0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4D1F0; ?RecordJournal@@YAXIPEBD_N@Z; PDB internal.
inline void global_RecordJournal(std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D1F0U)));
    target(p0, p1, p2);
}

// RVA 0x4D200; ?IsSoftware@SAdapterDesc@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool SAdapterDesc_IsSoftware(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D200U)));
    return target(self);
}

// RVA 0x4D230; ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D230U)));
    return target(self);
}

// RVA 0x4D270; ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D270U)));
    return target(self, p0, p1);
}

// RVA 0x4D300; ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D300U)));
    return target(self, p0);
}

// RVA 0x4D3A8; ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D3A8U)));
    return target(self);
}

// RVA 0x4D3E0; ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z; PDB internal.
inline void global_ReparentOutputs(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D3E0U)));
    target(p0, p1);
}

// RVA 0x4D860; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D860U)));
    target(self);
}

// RVA 0x4D880; ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D880U)));
    return target(self, p0, p1);
}

// RVA 0x4D910; ?Lock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D910U)));
    return target(self);
}

// RVA 0x4D930; ?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D930U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4DB2C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_fc736d87955f122b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB2CU)));
    return target(self);
}

// RVA 0x4DB60; ?RecordHRESULT@@YAJJPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULT(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB60U)));
    return target(p0, p1);
}

// RVA 0x4DBF0; ?Convert@CHDRConverterDx11@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DBF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4DED0; ?Render@CRenderPassQuad@RenderPassDx11@@QEAAJPEAUID3D11DeviceContext1@@PEAUID3D11Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DED0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E8BC; ?SetupRenderState@CRenderPassQuad@RenderPassDx11@@AEAAJPEAUID3D11DeviceContext1@@IIPEAPEAUID3DDeviceContextState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_SetupRenderState(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E8BCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4EBE0; ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_ClearAdapters(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBE0U)));
    target(self, p0);
}

// RVA 0x4EDA8; ?FinalRelease@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EDA8U)));
    target(self);
}

// RVA 0x4F0D0; ?Unlock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0D0U)));
    return target(self);
}

// RVA 0x4F120; ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F120U)));
    target(self, p0);
}

// RVA 0x4F150; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F150U)));
    return target();
}

// RVA 0x4F150; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F150U)));
    return target();
}

// RVA 0x4F150; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F150U)));
    return target();
}

// RVA 0x4F150; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F150U)));
    return target();
}

// RVA 0x4F150; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F150U)));
    return target();
}

// RVA 0x4F284; ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void UniqueHMODULE_attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F284U)));
    target(self, p0);
}

// RVA 0x4F4B0; ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F4B0U)));
    return target(self);
}

// RVA 0x4F5A0; ?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5A0U)));
    return target(self);
}

// RVA 0x4F5A0; ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5A0U)));
    return target(self);
}

// RVA 0x4F5A0; ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F5A0U)));
    return target(self);
}

// RVA 0x4F958; ?IsNonSequenceConsumer@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_IsNonSequenceConsumer(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F958U)));
    return target(self);
}

// RVA 0x4FB00; ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4FCD0; ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FCD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4FEF8; ?PrepareInfoForTelemetry@EnumAdapterByGpuPreferenceInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t EnumAdapterByGpuPreferenceInfo_PrepareInfoForTelemetry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FEF8U)));
    return target(self);
}

// RVA 0x500C8; ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1_NP6AX2KPEAX@Z3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRegistryWatcher_SetDWORDWatch(void* self, void* p0, const void* p1, const void* p2, bool p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x500C8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x501A8; ?Cleanup@CRegistryWatcher@@AEAAXXZ; PDB internal.
inline void CRegistryWatcher_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x501A8U)));
    target(self);
}

// RVA 0x50224; ?MarkPresent@CD3D12Device@@QEAAXPEBUDXGI_PRESENTSURFACE@@IPEBU_D3DKMT_PRESENT@@@Z; PDB internal.
inline void CD3D12Device_MarkPresent(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50224U)));
    target(self, p0, p1, p2);
}

// RVA 0x502A0; ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_3__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x502A0U)));
    return target(self, p0, p1);
}

// RVA 0x50334; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50334U)));
    target(self);
}

// RVA 0x50500; ?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50500U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50920; ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50920U)));
    return target(self, p0, p1);
}

// RVA 0x50960; ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50960U)));
    return target(self, p0);
}

// RVA 0x50AB0; ?AtlWinModuleTerm@ATL@@YAJPEAU_ATL_WIN_MODULE70@1@PEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlWinModuleTerm(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50AB0U)));
    return target(self, p0, p1);
}

// RVA 0x50B78; ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short____RemoveAll(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50B78U)));
    target(self);
}

// RVA 0x51140; ??$EqualDMF@$01@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_2(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51140U)));
    return target(p0, p1);
}

// RVA 0x5118C; ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z; PDB internal.
inline void CD3D12Device_AdjustPresentLimitSemaphore(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5118CU)));
    target(self, p0);
}

// RVA 0x51220; ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CD3D12Device_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51220U)));
    return target(self);
}

// RVA 0x51300; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51300U)));
    return target();
}

// RVA 0x51470; ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51470U)));
    return target(self, p0, p1);
}

// RVA 0x51C80; ?Convert@CHDRConverterDx12@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51C80U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x51EC8; ?Render@CRenderPassQuad@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@PEAUID3D12Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render_2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51EC8U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x523F4; ?EnsureRenderResourceForNode@CRenderPassQuad@RenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x523F4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52540; ?WaitForFence@WaitableFence@RenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitForFence(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52540U)));
    return target(self);
}

// RVA 0x525C8; ?SignalFence@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525C8U)));
    return target(self, p0);
}

// RVA 0x52624; ?DetermineNodeIndexFromCommandQueue@@YAIPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DetermineNodeIndexFromCommandQueue(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52624U)));
    return target(p0, p1);
}

// RVA 0x5269C; ?EnsureShaderResourceForNode@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_EnsureShaderResourceForNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5269CU)));
    return target(self, p0);
}

// RVA 0x52E5C; ?FinalRelease@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E5CU)));
    target(self);
}

// RVA 0x535B0; ?Release@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x535B0U)));
    return target(self);
}

// RVA 0x53620; ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53620U)));
    return target(self, p0, p1);
}

// RVA 0x53970; ?IsWARPOrRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsWARPOrRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53970U)));
    return target(p0);
}

// RVA 0x539F4; ?IsRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x539F4U)));
    return target(p0);
}

// RVA 0x53A70; ?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A70U)));
    return target(self, p0);
}

// RVA 0x53AB0; ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53AB0U)));
    return target(self);
}

// RVA 0x53BF0; ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BF0U)));
    return target(self);
}

// RVA 0x53C08; ?RestoreOriginalMode@CModule@@QEAAXXZ; PDB internal.
inline void CModule_RestoreOriginalMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C08U)));
    target(self);
}

// RVA 0x53CC0; ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_SwapChainDeath(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53CC0U)));
    target(p0, p1);
}

// RVA 0x53E40; ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_0__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E40U)));
    return target(self, p0, p1);
}

// RVA 0x53E60; ?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53E60U)));
    return target(self);
}

// RVA 0x540B0; ?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x540B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x54110; ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54110U)));
    return target(self);
}

// RVA 0x54170; ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54170U)));
    return target(self, p0, p1);
}

// RVA 0x54290; ?LOEnter@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54290U)));
    target(self);
}

// RVA 0x542A8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e1c6cdd49e85e292(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542A8U)));
    return target(p0);
}

// RVA 0x54320; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54320U)));
    return target();
}

// RVA 0x54320; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54320U)));
    return target();
}

// RVA 0x54330; ?QueryInterfaceTest@@YA_NPEAUIUnknown@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_QueryInterfaceTest(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54330U)));
    return target(p0, p1);
}

// RVA 0x54380; ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54380U)));
    return target(self);
}

// RVA 0x543C0; ??$EqualDMF@$0A@@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_0(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x543C0U)));
    return target(p0, p1);
}

// RVA 0x543D4; ?DestroyFullscreenProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFullscreenProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x543D4U)));
    target(self);
}

// RVA 0x544C0; ?LOLeave@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x544C0U)));
    target(self);
}

// RVA 0x545B0; ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGILightweightDevice_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x545B0U)));
    return target(self);
}

// RVA 0x545EC; ?IsHDREnabled@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHDREnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x545ECU)));
    return target(self);
}

// RVA 0x54640; ?Execute@CHDRConverter@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54640U)));
    return target(self, p0);
}

// RVA 0x54710; ?ExecuteInternal@CHDRConverter@@AEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_ExecuteInternal(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54710U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x54798; ?QueryDxgGameConfigStoreGPropHonorFSEWinCompat@@YA_NPEAUIGameConfigStore@ExecutionModel@@_N@Z; PDB internal.
[[nodiscard]] inline bool global_QueryDxgGameConfigStoreGPropHonorFSEWinCompat(void* p0, bool p1) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54798U)));
    return target(p0, p1);
}

// RVA 0x548D0; ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548D0U)));
    return target(self, p0);
}

// RVA 0x549E0; ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x549E0U)));
    return target(self, p0, p1);
}

// RVA 0x54EF0; ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIBaseAdapter_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54EF0U)));
    return target(self);
}

// RVA 0x54F70; ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54F70U)));
    return target(self);
}

// RVA 0x55140; ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55140U)));
    return target(self, p0);
}

// RVA 0x55178; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270490___cla_0e0fdaddf8857b5d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55178U)));
    return target(self);
}

// RVA 0x551B4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_2fb030a0edf33b70(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x551B4U)));
    return target(self);
}

// RVA 0x551E8; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024809___class_Valid_-2147024882__781f32c94730e2ae(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x551E8U)));
    return target(p0);
}

// RVA 0x55250; ??$EqualDMF@$02@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_3(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55250U)));
    return target(p0, p1);
}

// RVA 0x55270; ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55270U)));
    return target(self, p0);
}

// RVA 0x55580; ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55580U)));
    return target(self, p0);
}

// RVA 0x55630; ??_FAutoHRGN@@QEAAXXZ; PDB internal.
inline void AutoHRGN__default_constructor_closure(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55630U)));
    target(self);
}

// RVA 0x557EC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAADG@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____cb652424fed95427(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x557ECU)));
    return target(p0);
}

// RVA 0x559CC; ?WindowedSwapEffectUpgradePerAppDisabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_WindowedSwapEffectUpgradePerAppDisabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x559CCU)));
    return target(self);
}

// RVA 0x55B80; ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55B80U)));
    return target(self, p0);
}

// RVA 0x55BCC; ?HasAnyHdrOutput@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_HasAnyHdrOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55BCCU)));
    return target(self);
}

// RVA 0x55C90; ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C90U)));
    return target(self);
}

// RVA 0x55C90; ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55C90U)));
    return target(self);
}

// RVA 0x55CF0; ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CF0U)));
    return target(self, p0);
}

// RVA 0x55D80; ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_1__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55D80U)));
    return target(self, p0, p1);
}

// RVA 0x55E50; ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EscapeCB(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E50U)));
    return target(p0, p1);
}

// RVA 0x55ED0; ?CreateCompositionSurface@CDXGISwapChain@@IEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55ED0U)));
    return target(self, p0);
}

// RVA 0x560B0; ??$EqualDMF@$00@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_1(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x560B0U)));
    return target(p0, p1);
}

// RVA 0x57B40; ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x57B40; ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x57B40; ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x57B40; ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x57B40; ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x57B40; ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57B40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x58128; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAD@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024882___class_Valid_-2005270523__d886f00ca470931a(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58128U)));
    return target(p0);
}

// RVA 0x581A8; ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreatePresentLimitSemaphore(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x581A8U)));
    return target(p0);
}

// RVA 0x58480; ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58480U)));
    return target(self);
}

// RVA 0x58500; ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58500U)));
    return target(self, p0);
}

// RVA 0x586C0; ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x586C0U)));
    return target(self, p0);
}

// RVA 0x58860; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58860U)));
    target(p0);
}

// RVA 0x58880; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58880U)));
    return target(self, p0);
}

// RVA 0x588D0; ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DuplicateHandleSameAccess(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x588D0U)));
    return target(p0, p1);
}

// RVA 0x58980; ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58980U)));
    return target(self, p0, p1);
}

// RVA 0x5898C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_0b8b0a5de3dac1c9(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5898CU)));
    return target(self);
}

// RVA 0x589E0; ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z; PDB internal.
inline void CDXGIBaseAdapter_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x589E0U)));
    target(self, p0);
}

// RVA 0x58BD8; ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z; PDB internal.
inline void CDXGIFactory_FindBasicRender(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58BD8U)));
    target(self, p0);
}

// RVA 0x596C0; ?UnRegister@CTelemetryHelper@@UEAAXXZ; PDB internal.
inline void CTelemetryHelper_UnRegister(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x596C0U)));
    target(self);
}

// RVA 0x599E0; ?CreateInstance@?$CComCreator@V?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@@ATL@@SAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCreator_class_ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy____CreateInstance(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x599E0U)));
    return target(p0, p1, p2);
}

// RVA 0x59B40; ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ; PDB internal.
inline void CDXGIOutput_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B40U)));
    target(self);
}

// RVA 0x59B8C; ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B8CU)));
    target(self, p0, p1);
}

// RVA 0x59C20; ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z; PDB internal.
inline void CDXGIOutput_ForgetThisPrimary(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59C20U)));
    target(p0, p1);
}

// RVA 0x59D40; ?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x59EAC; ?GetConfigValueFromBuffer@@YAIPEBXK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetConfigValueFromBuffer(const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59EACU)));
    return target(p0, p1);
}

// RVA 0x59EE0; ?Release@?$CComPtrBase@UID3D12Device@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Device__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59EE0U)));
    target(self);
}

// RVA 0x59F10; ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeBuffers(void* self, std::uint32_t p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59F10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5A0E4; ?UnbindFromDwm@CDXGISwapChain@@QEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_UnbindFromDwm(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A0E4U)));
    target(self, p0);
}

// RVA 0x5A2C0; ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyBackBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A2C0U)));
    target(self);
}

// RVA 0x5A480; ?AddRef@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A480U)));
    return target(self);
}

// RVA 0x5A480; ?AddRef@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A480U)));
    return target(self);
}

// RVA 0x5A480; ?AddRef@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A480U)));
    return target(self);
}

// RVA 0x5A590; ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A590U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5A634; ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedResource(void* self, std::int32_t p0, void* p1, void* p2, void* p3, bool p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A634U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5A784; ?IsRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A784U)));
    return target(self);
}

// RVA 0x5A870; ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A870U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5AAA8; ?IsWindowedSwapEffectUpgradeRequired@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsWindowedSwapEffectUpgradeRequired(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AAA8U)));
    return target(self);
}

// RVA 0x5ABB0; ?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ABB0U)));
    return target(self);
}

// RVA 0x5AC40; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AC40U)));
    return target();
}

// RVA 0x5AD58; ?IdempotentInitialze@GPMHelper@@QEAAXXZ; PDB internal.
inline void GPMHelper_IdempotentInitialze(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AD58U)));
    target(self);
}

// RVA 0x5ADD0; ?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ADD0U)));
    return target(self, p0);
}

// RVA 0x5ADF0; ?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ADF0U)));
    return target(self);
}

// RVA 0x5AE60; ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z; PDB internal.
inline void CDXGIOutputDuplication_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE60U)));
    target(self, p0);
}

// RVA 0x5AE90; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE90U)));
    return target();
}

// RVA 0x5AEA0; ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AEA0U)));
    return target(self);
}

// RVA 0x5AEA0; ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AEA0U)));
    return target(self);
}

// RVA 0x5B080; ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B080U)));
    return target(self);
}

// RVA 0x5B228; ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B228U)));
    target(p0);
}

// RVA 0x5B388; ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_InitThunks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B388U)));
    return target(self);
}

// RVA 0x5B5D0; ?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B5D0U)));
    return target(self, p0);
}

// RVA 0x5B754; ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterDriverVersionBlocked(const void* self, const void* p0, void* p1) {
    using Fn = bool (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B754U)));
    return target(self, p0, p1);
}

// RVA 0x5B8EC; ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_QueryBlockListDatabase(const void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = bool (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B8ECU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5BA20; ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA20U)));
    return target(self, p0);
}

// RVA 0x5BA50; ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA50U)));
    target(self);
}

// RVA 0x5BA50; ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA50U)));
    target(self);
}

// RVA 0x5BA80; ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA80U)));
    return target(self);
}

// RVA 0x5BD70; ?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BD70U)));
    return target(self, p0);
}

// RVA 0x5BE40; ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BE50; ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE50U)));
    return target(self, p0);
}

// RVA 0x5BEC0; ?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BEC0U)));
    return target(self, p0);
}

// RVA 0x5BED8; ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z; PDB internal.
inline void CDXGISwapChain_BuildBackBufferPrimaryDescs(void* p0, void* p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BED8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5C060; ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z; PDB internal.
[[nodiscard]] inline bool global_operator(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C060U)));
    return target(p0, p1);
}

// RVA 0x5C1D0; ?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C1D0U)));
    return target(self);
}

// RVA 0x5C2A0; ?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C2A0U)));
    return target(self, p0, p1);
}

// RVA 0x5C2FC; ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ; PDB internal.
inline void ProxyWindow_DestroyProxyWindowImpl(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C2FCU)));
    target(self);
}

// RVA 0x5C3BC; ?Convert@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIResource@@0PEAUISwapChainEffect@@@Z; PDB internal.
inline void CDXGISwapChainWrapper_Convert(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C3BCU)));
    target(self, p0, p1, p2);
}

// RVA 0x5C6BC; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAACA@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____e34753aa17f966ad(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C6BCU)));
    return target(p0);
}

// RVA 0x5C708; ?GetServiceInfo@GPMHelper@@AEAAJPEAUGPMServiceInfo@@PEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t GPMHelper_GetServiceInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C708U)));
    return target(self, p0, p1);
}

// RVA 0x5CA38; ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void global_SetPrimarySurfacePrivateData(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA38U)));
    target(p0, p1, p2);
}

// RVA 0x5CAA0; ?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CAA0U)));
    return target(self, p0);
}

// RVA 0x5CAE0; ?GetEnabledMask@EffectsInfo@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t EffectsInfo_GetEnabledMask(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CAE0U)));
    return target(self);
}

// RVA 0x5CB10; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB10U)));
    target(p0, p1, p2);
}

// RVA 0x5CB20; ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ; PDB internal.
inline void CD3D12Device_DeviceCompletedHWNDFullscreenTransition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__c940b4182f8e7266(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ReleaseResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self, p0);
}

// RVA 0x5CB20; ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetTransitionalPrimaryResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self, p0);
}

// RVA 0x5CB20; ?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z; PDB internal.
inline void CD3D12Device_Unmap(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self, p0, p1);
}

// RVA 0x5CB20; ?Unmap@CSourceBitsDIBSection@@UEAAXXZ; PDB internal.
inline void CSourceBitsDIBSection_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self);
}

// RVA 0x5CB20; ?on_result@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEBUTipReportingInfo@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___cfffcd5e566e494e(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB20U)));
    target(self, p0);
}

// RVA 0x5CB3C; ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB3CU)));
    return target(self);
}

// RVA 0x5CC10; ?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CC10U)));
    return target(self, p0, p1);
}

// RVA 0x5CCFC; ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z; PDB internal.
[[nodiscard]] inline void* CModule_SDKLoadLibraryW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CCFCU)));
    return target(self, p0);
}

// RVA 0x5CF34; ?TryTakeModeChangeLock@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_TryTakeModeChangeLock(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF34U)));
    return target(self);
}

// RVA 0x5CFA8; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____db27d68395b9b9ed(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CFA8U)));
    return target(p0);
}

// RVA 0x5D000; ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D000U)));
    return target(self, p0, p1);
}

// RVA 0x5D090; ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D090U)));
    return target(self, p0);
}

// RVA 0x5D244; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_0a431dc0f710b3fa(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D244U)));
    return target(self);
}

// RVA 0x5D290; ?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D290U)));
    return target(self, p0, p1);
}

// RVA 0x5D2B0; ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D2B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D4B0; ?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4B0U)));
    return target(self, p0, p1);
}

// RVA 0x5D4D0; ?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Fence_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D570; ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_4(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D570U)));
    return target(p0);
}

// RVA 0x5D580; ?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D580U)));
    return target(self);
}

// RVA 0x5D5C0; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5C0U)));
    return target(p0);
}

// RVA 0x5D5C0; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5C0U)));
    return target(p0);
}

// RVA 0x5D9A0; ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_4(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D9A0U)));
    target(p0, p1);
}

// RVA 0x5D9C0; ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_1(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D9C0U)));
    target(p0, p1);
}

// RVA 0x5D9D0; ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_3(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D9D0U)));
    target(p0, p1);
}

// RVA 0x5DB60; ?Release@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB60U)));
    return target(self);
}

// RVA 0x5DB8C; ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObjectRootEx_struct_ILockOwner__SafeAddUse(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB8CU)));
    return target(self);
}

// RVA 0x5DBD0; ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DBD0U)));
    return target(self, p0, p1);
}

// RVA 0x5DD80; ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_3(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DD80U)));
    return target(p0);
}

// RVA 0x5DD90; ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DD90U)));
    return target(p0);
}

// RVA 0x5DDA0; ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_0(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDA0U)));
    target(p0, p1);
}

// RVA 0x5DDC0; ?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDC0U)));
    return target(self, p0);
}

// RVA 0x5E2A0; ?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E2A0U)));
    return target(self, p0);
}

// RVA 0x5E2B8; ?ETWRundown@CLazyModule@@QEAAXXZ; PDB internal.
inline void CLazyModule_ETWRundown(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E2B8U)));
    target(self);
}

// RVA 0x5E6C0; ?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6C0U)));
    return target(self);
}

// RVA 0x5E6D0; ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z; PDB internal.
inline void CDXGIOutput_GetMonitorRect(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6D0U)));
    target(self, p0);
}

// RVA 0x5E9C0; ?Delete@?$CUseCountedObject@VCD3D12Fence@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9C0U)));
    target(p0);
}

// RVA 0x5E9C0; ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9C0U)));
    target(p0);
}

// RVA 0x5E9C0; ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9C0U)));
    target(self);
}

// RVA 0x5E9F0; ?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9F0U)));
    return target(self, p0);
}

// RVA 0x5EA10; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EA10U)));
    target(p0);
}

// RVA 0x5EA30; ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_1(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EA30U)));
    return target(p0);
}

// RVA 0x5ED40; ?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED40U)));
    return target(self);
}

// RVA 0x5ED50; ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_CreateProxyWindowImpl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED50U)));
    return target(self, p0);
}

// RVA 0x5F010; ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F010U)));
    return target(self);
}

// RVA 0x5F058; ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGISwapChain_SetDecodeBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F058U)));
    target(self, p0);
}

// RVA 0x5F1C4; ?EvalAvailability@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_EvalAvailability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F1C4U)));
    target(self);
}

// RVA 0x5F340; ?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F340U)));
    return target(self);
}

// RVA 0x5F450; ?GetRequiredIndirectDisplayUsage@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetRequiredIndirectDisplayUsage(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F450U)));
    return target(self);
}

// RVA 0x5F570; ?LOTryEnter@CLockOwner@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F570U)));
    return target(self);
}

// RVA 0x5F700; ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSubresourceSurface(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1);
}

// RVA 0x5F700; ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_GetContextResolver(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetCurrentResourceAndCommandQueue@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F700; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrimaryDesc(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1);
}

// RVA 0x5F700; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetSwapChainObject@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1);
}

// RVA 0x5F700; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?InsertImplicitSync@SwapChainAssistant@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self);
}

// RVA 0x5F700; ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_Map(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F700; ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Map(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1);
}

// RVA 0x5F700; ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentMultiplaneOverlay(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F700; ?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_QueryScanoutCaps(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5F700; ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetEvictionPriority(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetHardwareProtection(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0, p1);
}

// RVA 0x5F700; ?SetPassthrough@CHDRConverter@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetSwapChainInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self, p0);
}

// RVA 0x5F700; ?Unmap@CD3D12Resource@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Unmap(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F700U)));
    return target(self);
}

// RVA 0x5F710; ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_EmulateScalingNone(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F710U)));
    target(self, p0, p1, p2);
}

// RVA 0x5FA60; ?SupportsOverlays@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA60U)));
    return target(self);
}

// RVA 0x5FAF8; ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_TryCreateWatchdogThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FAF8U)));
    target(self);
}

// RVA 0x5FBF0; ?PreferPhysicallyContiguous@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_PreferPhysicallyContiguous(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBF0U)));
    return target(self);
}

// RVA 0x5FC64; ?InitializeDX12InterfaceSupport@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeDX12InterfaceSupport(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC64U)));
    target(self);
}

// RVA 0x5FDF0; ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_NodeIndexFromQueue(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FDF0U)));
    return target(p0);
}

// RVA 0x5FE44; ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE44U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FE44; ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE44U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FF10; ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF10U)));
    return target(self);
}

// RVA 0x5FF74; ?InferBackbufferDimensions@CDXGISwapChain@@IEAAXPEAUHWND__@@PEAI1_N@Z; PDB internal.
inline void CDXGISwapChain_InferBackbufferDimensions(void* self, void* p0, void* p1, void* p2, bool p3) {
    using Fn = void (*)(void*, void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF74U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x600E0; ?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ; PE export.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ; PE export.
[[nodiscard]] inline void* CDXGIAdapter_GetRdpAdapter(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ; PE export.
[[nodiscard]] inline void* CD3D12Resource_GetSharedHandleInternal(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?IsDCOutstanding@CD3D12Resource@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_IsDCOutstanding(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_IsMaximumFrameLatencyReached(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self, p0);
}

// RVA 0x600E0; ?IsPassthrough@CHDRConverter@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__aea98294038cb379(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x600E0; ?PIXBeginCapture@@YAJIPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXBeginCapture(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(p0, p1);
}

// RVA 0x600E0; ?PIXEndCapture@@YAJH@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXEndCapture(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(p0);
}

// RVA 0x600E0; ?PIXGetCaptureState@@YAIXZ; PE export.
[[nodiscard]] inline std::uint32_t global_PIXGetCaptureState() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target();
}

// RVA 0x600E0; ?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_RotateResourceIdentities(void* self, void* p0, const void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x600E0; ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E0U)));
    return target(self);
}

// RVA 0x605C0; ?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x605C0U)));
    return target(self);
}

// RVA 0x605C0; ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainApplicationClass_GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x605C0U)));
    return target(self);
}

// RVA 0x60900; ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60900U)));
    return target(self);
}

// RVA 0x60AD0; ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60AD0U)));
    return target(self, p0);
}

// RVA 0x60C40; ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60C40U)));
    return target(self, p0);
}

// RVA 0x60CB0; ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CB0U)));
    return target(self, p0);
}

// RVA 0x61268; ?ApplyModeChangeOnLaunch@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyModeChangeOnLaunch(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61268U)));
    return target(self);
}

// RVA 0x613D8; ?EvaluateBufferUpgradeEligibility@CModule@@QEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool CModule_EvaluateBufferUpgradeEligibility(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x613D8U)));
    return target(self, p0);
}

// RVA 0x614F0; ?GetAppCompatString@@YAHPEA_KPEAD_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppCompatString(void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x614F0U)));
    return target(p0, p1, p2);
}

// RVA 0x61A98; ?InitBufferUpgradeEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBufferUpgradeEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A98U)));
    target(self);
}

// RVA 0x61C0C; ?InitPresentEffectsDeviceApplicability@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsDeviceApplicability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61C0CU)));
    target(self);
}

// RVA 0x61D08; ?InitPresentEffectsEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D08U)));
    target(self);
}

// RVA 0x62370; ?InitWindowedSwapEffectUpgrade@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitWindowedSwapEffectUpgrade(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62370U)));
    target(self);
}

// RVA 0x625F0; ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CModule_InsertFactory(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x625F0U)));
    target(self, p0);
}

// RVA 0x627A4; ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ; PDB internal.
inline void CModule_QueryMaximizedWindowedFullscreen(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627A4U)));
    target(self);
}

// RVA 0x63360; ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__FlipPresentCore(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63360U)));
    return target(self);
}

// RVA 0x63D90; ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipPresentToDWM(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, const void* p5, const void* p6, const void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63D90U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x64768; ?IsBufferUpgradeEligible@CDXGISwapChain@@QEBA_N_N0@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBufferUpgradeEligible(const void* self, bool p0, bool p1) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64768U)));
    return target(self, p0, p1);
}

// RVA 0x6507C; ?LogSwapChainCreationEvent@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_LogSwapChainCreationEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6507CU)));
    target(self);
}

// RVA 0x65370; ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65370U)));
    return target(self, p0, p1);
}

// RVA 0x65468; ?EnsureTextureTableSize@CDXGIIndirectSwapChain@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_EnsureTextureTableSize(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65468U)));
    return target(self, p0, p1);
}

// RVA 0x658EC; ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x658ECU)));
    target(self);
}

// RVA 0x659DC; ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FlushDevice(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x659DCU)));
    target(self);
}

// RVA 0x65A64; ?FreeTableSlot@CDXGIIndirectSwapChain@@AEAAXI@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FreeTableSlot(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A64U)));
    target(self, p0);
}

// RVA 0x65BE0; ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Open(void* self, void* p0, std::uint32_t p1, std::int32_t p2, const void* p3, void* p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65BE0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x66000; ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66000U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x66290; ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66290U)));
    return target(self, p0, p1);
}

// RVA 0x67568; ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_RemoveGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67568U)));
    target(self, p0);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IActivationFactory__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IClosable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurface__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositionTarget@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositor@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositor__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositorController@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__ICompositorController__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerSta_aced801b7b8e406e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICompositorInterop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositorInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIContainerVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IContainerVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Core__ICoreWindow__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDesktopDevicePartner3__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDevice__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisualPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIInspectable@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IInspectable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIRestrictedErrorInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IRestrictedErrorInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UISpriteVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ISpriteVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679C4; ?InternalRelease@?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisualCollection__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679C4U)));
    return target(self);
}

// RVA 0x679F4; ?IsWinComp@CLazyModule@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CLazyModule_IsWinComp(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679F4U)));
    return target(self, p0);
}

// RVA 0x67A44; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A44U)));
    return target(self, p0);
}

// RVA 0x67A44; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A44U)));
    return target(self, p0);
}

// RVA 0x67A44; ??4?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAAPEAUID3D11Texture2D@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11Texture2D__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A44U)));
    return target(self, p0);
}

// RVA 0x67A44; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A44U)));
    return target(self, p0);
}

// RVA 0x67A70; ?UCUseReleaseReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseReleaseReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A70U)));
    target(p0);
}

// RVA 0x67AD0; ?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67AD0U)));
    return target(self, p0, p1);
}

// RVA 0x67AE8; ?Cleanup@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67AE8U)));
    target(self);
}

// RVA 0x67C0C; ??R?$unique_usecntptr_deleter@UID3D11DeviceContext5@@@@QEBAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11DeviceContext5__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C0CU)));
    target(self, p0);
}

// RVA 0x67C0C; ??R?$unique_usecntptr_deleter@UID3D11Fence@@@@QEBAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11Fence__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C0CU)));
    target(self, p0);
}

// RVA 0x67C6C; ?Reset@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C6CU)));
    target(self);
}

// RVA 0x67CDC; ?WaitForIdle@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_WaitForIdle(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67CDCU)));
    target(self);
}

// RVA 0x68550; ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68550U)));
    return target(self, p0, p1);
}

// RVA 0x68570; ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68570U)));
    return target(self, p0);
}

// RVA 0x68688; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_b2b4459938059ba8(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68688U)));
    return target(self);
}

// RVA 0x68830; ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ; PDB internal.
inline void CDXGIOutputDuplication_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68830U)));
    target(self);
}

// RVA 0x689B8; ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_ReleaseUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x689B8U)));
    target(p0);
}

// RVA 0x68A94; ?WaitForLinkConfigDone@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForLinkConfigDone(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A94U)));
    return target(self);
}

// RVA 0x68C60; ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_89(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C60U)));
    target(p0, p1);
}

// RVA 0x68EA0; ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_87(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EA0U)));
    target(p0, p1);
}

// RVA 0x68EA0; ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_88(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EA0U)));
    target(p0, p1);
}

// RVA 0x68EA0; ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_91(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EA0U)));
    target(p0, p1);
}

// RVA 0x68F40; ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void TComObject_class_CD3D12Device__CreateInstance(const void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F40U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x6901C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_d8cb0cad72c45ec4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6901CU)));
    return target(self);
}

// RVA 0x6942C; ?CheckHybridCrossAdapterScanOutSupported@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CheckHybridCrossAdapterScanOutSupported(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6942CU)));
    target(self, p0);
}

// RVA 0x69620; ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_AcquireExclusiveModeMutex(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69620U)));
    return target(self);
}

// RVA 0x69B30; ?CreateWindowedIntermediateProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_CreateWindowedIntermediateProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69B30U)));
    target(self);
}

// RVA 0x6A00C; ?ReportJournal@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReportJournal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A00CU)));
    target(self);
}

// RVA 0x6A0DC; ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z; PDB internal.
inline void CDXGIOutput_FindClosestMatchingModeValidate(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A0DCU)));
    target(self, p0, p1);
}

// RVA 0x6A3D0; ?UCUseAddReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseAddReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A3D0U)));
    target(p0);
}

// RVA 0x6A658; ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z; PDB internal.
[[nodiscard]] inline bool CDDI_PRIMARY_DESC_flip_compatible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A658U)));
    return target(self, p0);
}

// RVA 0x6A698; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_3026ed4bea6135eb(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A698U)));
    return target(self);
}

// RVA 0x6A730; ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A730U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x6A870; ?ReturnCreatedFence@CD3D12Device@@AEAAJJPEAUID3D12Fence@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedFence(void* self, std::int32_t p0, void* p1, bool p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A870U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6A990; ?CheckDxgiDebugDll@@YAXXZ; PDB internal.
inline void global_CheckDxgiDebugDll() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A990U)));
    target();
}

// RVA 0x6AA64; ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReleaseLastIndirectBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA64U)));
    return target(self, p0, p1);
}

// RVA 0x6AB04; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_ce0bc14b51966bb4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB04U)));
    return target(self);
}

// RVA 0x6AC7C; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC7CU)));
    target(self, p0);
}

// RVA 0x6ACC0; ?Attach@?$CComPtrBase@VCD3D12Device@@@ATL@@QEAAXPEAVCD3D12Device@@@Z; PDB internal.
inline void CComPtrBase_class_CD3D12Device__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ACC0U)));
    target(self, p0);
}

// RVA 0x6ADE4; ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_IsValidWindowMessage(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADE4U)));
    return target(self);
}

// RVA 0x6AF14; ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF14U)));
    return target(self);
}

// RVA 0x6AF6C; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF6CU)));
    return target(self, p0);
}

// RVA 0x6AFB0; ??$Sample@$0BM@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_28(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFB0U)));
    target(p0, p1);
}

// RVA 0x6AFB0; ??$Sample@$0BN@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_29(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFB0U)));
    target(p0, p1);
}

// RVA 0x6AFE0; ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFE0U)));
    target(self);
}

// RVA 0x6B0E0; ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B0E0U)));
    return target(self, p0, p1);
}

// RVA 0x6B0F8; ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetCurrentProxySurface(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B0F8U)));
    return target(self);
}

// RVA 0x6B124; ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupportedImpl(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B124U)));
    return target(self);
}

// RVA 0x6B150; ?ReleaseModeChangeLock@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReleaseModeChangeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B150U)));
    target(self);
}

// RVA 0x6B1C0; ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIOutput__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B1C0U)));
    return target();
}

// RVA 0x6B1E8; ?ResolutionExceedsLimit@DetourBehaviors@@QEAA_NII@Z; PDB internal.
[[nodiscard]] inline bool DetourBehaviors_ResolutionExceedsLimit(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B1E8U)));
    return target(self, p0, p1);
}

// RVA 0x6B270; ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12Device__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B270U)));
    return target(self, p0, p1);
}

// RVA 0x6CC20; ?DetourLoadImageHlp@@YAPEAU_DETOUR_SYM_INFO@@XZ; PDB internal.
[[nodiscard]] inline void* global_DetourLoadImageHlp() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC20U)));
    return target();
}

// RVA 0x6D920; ?detour_gen_brk@@YAPEAEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* global_detour_gen_brk(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D920U)));
    return target(p0, p1);
}

// RVA 0x6D970; ?detour_is_code_filler@@YAKPEAE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_detour_is_code_filler(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D970U)));
    return target(p0);
}

// RVA 0x6EBC0; ?CopyBytes@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytes(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EBC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EE40; ?CopyBytesPrefix@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesPrefix(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EE40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EE80; ?CopyBytesSegment@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesSegment(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EE80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EED0; ?CopyBytesRax@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesRax(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EED0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EF20; ?CopyBytesJump@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesJump(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EF20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EF90; ?Invalid@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Invalid(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EF90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EFA0; ?Copy0F@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EFA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EFE0; ?Copy0F78@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F78(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EFE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F020; ?Copy66@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy66(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F020U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F060; ?Copy67@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy67(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F060U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F0B0; ?CopyF2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F0B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F100; ?CopyF3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F150; ?CopyF6@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF6(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F150U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F170; ?CopyF7@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF7(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F170U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F190; ?CopyFF@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyFF(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F230; ?CopyVex2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F230U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F260; ?CopyVex3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F260U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6F2B0; ?CopyVexCommon@CDetourDis@@IEAAPEAEEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVexCommon(void* self, std::uint8_t p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, std::uint8_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F2B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71EB0; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71EB0U)));
    target(p0, p1, p2);
}

// RVA 0x72C4C; ??Fatomic_ref_count@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t atomic_ref_count_operator--(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72C4CU)));
    return target(self);
}

// RVA 0x73110; ?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73110U)));
    target(self);
}

// RVA 0x73110; ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73110U)));
    target(self);
}

// RVA 0x73110; ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73110U)));
    target(self);
}

// RVA 0x73110; ?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73110U)));
    target(self);
}

// RVA 0x73110; ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73110U)));
    target(self);
}

// RVA 0x74A98; ?close@?$handle_type@Ubstr_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__bstr_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74A98U)));
    target(self);
}

// RVA 0x74AC0; ?close@?$handle_type@Uheap_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__heap_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74AC0U)));
    target(self);
}

// RVA 0x74B00; ?close@?$handle_type@Uhstring_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__hstring_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B00U)));
    target(self);
}

// RVA 0x74BBC; ?create_hstring_on_heap@impl@winrt@@YAPEAUhstring_header@12@PEBGI@Z; PDB internal.
[[nodiscard]] inline void* impl_create_hstring_on_heap(void* self, const void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74BBCU)));
    return target(self, p0, p1);
}

// RVA 0x74D94; ?precreate_hstring_on_heap@impl@winrt@@YAPEAUshared_hstring_header@12@I@Z; PDB internal.
[[nodiscard]] inline void* impl_precreate_hstring_on_heap(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74D94U)));
    return target(self, p0);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIAgileObject@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileObject__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIAgileReference@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileReference__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIContextCallback@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IContextCallback__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UILanguageExceptionErrorInfo2@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__ILanguageExceptionErrorInfo2__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIMarshal@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IMarshal__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IRestrictedErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIActivationFactory@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IActivationF_e87fd08e6e1f177c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IUnknown__vo_0f4effcc872330b0(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x75094; ?unconditional_release_ref@IUnknown@Foundation@Windows@winrt@@AEAAXXZ; PDB internal.
inline void IUnknown_unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75094U)));
    target(self);
}

// RVA 0x756AC; ?Error@_com_error@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t com_error_Error(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756ACU)));
    return target(self);
}

// RVA 0x756C0; ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756C0U)));
    return target(self, p0, p1);
}

// RVA 0x756D8; ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IDXGISurface__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756D8U)));
    return target(self, p0);
}

// RVA 0x75770; ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75770U)));
    return target(self);
}

// RVA 0x7580C; ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7580CU)));
    target(self, p0);
}

// RVA 0x75848; ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpEndSystemMemoryCreation(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75848U)));
    target(self, p0, p1);
}

// RVA 0x758E4; ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesCreate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x758E4U)));
    target(p0);
}

// RVA 0x75AA4; ?DxSecurityAttributesRelease@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesRelease(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AA4U)));
    target(p0);
}

// RVA 0x75B54; ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIMutexInSeparateThread_InitMutex(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B54U)));
    return target(self, p0);
}

// RVA 0x75CCC; ?SetHandleIntegrityLevel@@YAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SetHandleIntegrityLevel(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CCCU)));
    return target(p0, p1);
}

// RVA 0x763F4; ?ApplyDedicatedMemoryForUMA@@YAXPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
inline void global_ApplyDedicatedMemoryForUMA(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x763F4U)));
    target(p0);
}

// RVA 0x7644C; ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7644CU)));
    return target(p0);
}

// RVA 0x76900; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76900U)));
    return target(self, p0, p1);
}

// RVA 0x76900; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76900U)));
    return target(self, p0, p1);
}

// RVA 0x76920; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76A14; ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsD3D10Level9(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A14U)));
    return target(p0);
}

// RVA 0x76A40; ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A40U)));
    return target(self);
}

// RVA 0x76A60; ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A60U)));
    return target(self, p0, p1);
}

// RVA 0x76B20; ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76C30; ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C30U)));
    return target(self);
}

// RVA 0x76E50; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76E6C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E6CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x77080; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPr_347095ab25a2345f(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77080U)));
    return target(self, p0, p1);
}

// RVA 0x77110; ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77110U)));
    return target(self, p0);
}

// RVA 0x77470; ?next@OutputEnumerator@@QEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* OutputEnumerator_next(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77470U)));
    return target(self);
}

// RVA 0x77670; ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_2(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77670U)));
    target(p0, p1);
}

// RVA 0x77680; ??$EqualDMF@$03@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_4(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77680U)));
    return target(p0, p1);
}

// RVA 0x776B0; ??$Sample@$09@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_10(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x776B0U)));
    target(p0, p1);
}

// RVA 0x77760; ??$Sample@$0BI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_24(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77760U)));
    target(p0, p1);
}

// RVA 0x777E0; ??$Sample@$0FH@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_87(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777E0U)));
    target(p0, p1);
}

// RVA 0x777E0; ??$Sample@$0FL@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_91(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777E0U)));
    target(p0, p1);
}

// RVA 0x77840; ??$Sample@$0FI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_88(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77840U)));
    target(p0, p1);
}

// RVA 0x778A0; ??$Sample@$0FJ@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_89(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x778A0U)));
    target(p0, p1);
}

// RVA 0x77928; ??$StretchScanline@$09$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77928U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x779B4; ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x779B4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77A48; ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A48U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77A48; ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A48U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77ADC; ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77ADCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77B70; ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77B70U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77C04; ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77C04; ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77C04; ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77C98; ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C98U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77D2C; ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D2CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77DB8; ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DB8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77E6C; ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E6CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77E6C; ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E6CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77F20; ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F20U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77FD4; ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78088; ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78088U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78088; ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78088U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78088; ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78088U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7813C; ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7813CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x781F0; ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781F0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x781F0; ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781F0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78294; ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78294U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78294; ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78294U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78360; ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78360U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78360; ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78360U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78360; ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78360U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78360; ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78360U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7842C; ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7842CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7842C; ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7842CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x784F8; ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x784F8; ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x785C4; ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x785C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x785C4; ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x785C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x786B0; ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x786B0; ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786B0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x788D8; ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788D8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x788D8; ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788D8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x789EC; ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x789EC; ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78B00; ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78C14; ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78C14U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78C14; ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78C14U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78D28; ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D28U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78E00; ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E00U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78F04; ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78F04; ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79008; ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79008U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7910C; ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7910CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79210; ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79210U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79210; ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79210U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79210; ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79210U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79314; ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79314U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79418; ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79418U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x794A4; ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x794A4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79538; ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79538U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79538; ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79538U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x795CC; ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x795CCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79660; ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79660U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x796F4; ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796F4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x796F4; ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796F4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x796F4; ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x796F4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79788; ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79788U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x79820; ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_0(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79820U)));
    return target(p0);
}

// RVA 0x79830; ??$WritePixel@$09@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_10(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79830U)));
    target(p0, p1);
}

// RVA 0x798E0; ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_24(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x798E0U)));
    target(p0, p1);
}

// RVA 0x79990; ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_28(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79990U)));
    target(p0, p1);
}

// RVA 0x79990; ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_29(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79990U)));
    target(p0, p1);
}

// RVA 0x79A30; ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_85(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A30U)));
    target(p0, p1);
}

// RVA 0x79AC0; ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_86(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79AC0U)));
    target(p0, p1);
}

// RVA 0x7A940; ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_4__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A940U)));
    return target(self, p0, p1);
}

// RVA 0x7A9B4; ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z; PDB internal.
inline void global_ConvertingRotatingStretchBlt(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A9B4U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7ACC4; ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ACC4U)));
    target(self);
}

// RVA 0x7AD20; ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD20U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x7AD50; ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7ADB0; ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ADB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7AE50; ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AE50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7BC70; ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BC70U)));
    return target(self, p0);
}

// RVA 0x7BCA0; ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BCA0U)));
    return target(self, p0);
}

// RVA 0x7BCD0; ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsDIBSection_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BCD0U)));
    target(self, p0);
}

// RVA 0x7BCF0; ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BCF0U)));
    target(self, p0);
}

// RVA 0x7BD20; ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD20U)));
    return target(self, p0);
}

// RVA 0x7BD40; ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD40U)));
    return target(self, p0);
}

// RVA 0x7C6FC; ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceDataForDIB(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C6FCU)));
    return target(self, p0);
}

// RVA 0x7C9F0; ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9F0U)));
    return target(self, p0);
}

// RVA 0x7CB70; ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIHMDEmulatedOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB70U)));
    return target(self);
}

// RVA 0x7CB80; ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetOwnerDevice(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB80U)));
    return target(self, p0, p1);
}

// RVA 0x7CC40; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CC40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CC40; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CC40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CC40; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CC40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CD40; ?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetStereoCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CD40U)));
    return target(self, p0);
}

// RVA 0x7CDA0; ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsCompatibleWithDevice(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDA0U)));
    return target(p0, p1);
}

// RVA 0x7CE30; ?IsGetDescCacheDirty@CDXGIOutput@@SA_NKKAEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsGetDescCacheDirty(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = bool (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE30U)));
    return target(p0, p1, p2);
}

// RVA 0x7CE78; ?IsInternalTopology@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsInternalTopology(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE78U)));
    return target(self);
}

// RVA 0x7CF30; ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsDIBSection_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF30U)));
    target(self, p0, p1);
}

// RVA 0x7CF50; ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF50U)));
    target(self, p0, p1);
}

// RVA 0x7CFA0; ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CFA0U)));
    return target(self, p0, p1);
}

// RVA 0x7D0B0; ?OverwriteRef@CDXGIOutput@@QEAAXPEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_OverwriteRef(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D0B0U)));
    target(self, p0);
}

// RVA 0x7D1D0; ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D1D0U)));
    return target(self, p0, p1);
}

// RVA 0x7D1D0; ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D1D0U)));
    return target(self, p0, p1);
}

// RVA 0x7D604; ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z; PDB internal.
inline void global_ResolvingNonConvertingCopy(void* p0, void* p1, void* p2, const void* p3) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D604U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7D800; ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D800U)));
    return target(self, p0);
}

// RVA 0x7D8D8; ?SetGamma@CDXGIOutput@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGamma(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D8D8U)));
    return target(self, p0);
}

// RVA 0x7D9D0; ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D9D0U)));
    return target(self, p0);
}

// RVA 0x7DB70; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DB70; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DB70; ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7DB8C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7DB8C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___489697e8e60145c9(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7DB8C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___eda45c36a695d888(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB8CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7DDB0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___96ab26afe3a2fe34(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDB0U)));
    return target(self, p0, p1);
}

// RVA 0x7DDB0; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___b25c83b6edb1088b(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDB0U)));
    return target(self, p0, p1);
}

// RVA 0x7DDE0; ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DDE0U)));
    return target(self, p0, p1);
}

// RVA 0x7DED0; ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ; PDB internal.
inline void CSourceBitsExistingDXGISurface_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DED0U)));
    target(self);
}

// RVA 0x7DFC4; ?gammaToLinear@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_gammaToLinear(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DFC4U)));
    return target(p0);
}

// RVA 0x7E000; ?linearToGamma@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_linearToGamma(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E000U)));
    return target(p0);
}

// RVA 0x7E100; ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t float16_toFloat32_AsUINT32Bits(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E100U)));
    return target(self);
}

// RVA 0x80C70; ??4?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionDevice__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80C70U)));
    return target(self, p0);
}

// RVA 0x80C70; ??4?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionVisual__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80C70U)));
    return target(self, p0);
}

// RVA 0x80D64; ??4?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@QEAAAEAU01@$$QEAU01@@Z; PDB internal.
[[nodiscard]] inline void* com_ptr_struct_winrt__impl__IRestrictedErrorInfo__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80D64U)));
    return target(self, p0);
}

// RVA 0x80D64; ??4IUnknown@Foundation@Windows@winrt@@QEAAAEAU0123@$$QEAU0123@@Z; PDB internal.
[[nodiscard]] inline void* IUnknown_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80D64U)));
    return target(self, p0);
}

// RVA 0x80E04; ??RAsyncActionCompletedHandler@Foundation@Windows@winrt@@QEBA@AEBUIAsyncAction@123@AEBW4AsyncStatus@123@@Z; PDB internal.
inline void AsyncActionCompletedHandler_operator(const void* self, const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80E04U)));
    target(self, p0, p1);
}

// RVA 0x80F6C; ?AddAppCompatPolicy@@YAXPEBGPEBU_EVENT_DESCRIPTOR@@0@Z; PDB internal.
inline void global_AddAppCompatPolicy(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80F6CU)));
    target(p0, p1, p2);
}

// RVA 0x811F0; ?AddAppCompatPolicyForModeChangeOnLaunch@@YAXXZ; PDB internal.
inline void global_AddAppCompatPolicyForModeChangeOnLaunch() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x811F0U)));
    target();
}

// RVA 0x81340; ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModuleT_class_CModule__AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81340U)));
    return target(self, p0);
}

// RVA 0x81370; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_b6e715c0a46d69a1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81370U)));
    return target(self);
}

// RVA 0x81390; ?AddRef@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_de608639e10bb673(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81390U)));
    return target(self);
}

// RVA 0x81410; ?AddRef@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81410U)));
    return target(self);
}

// RVA 0x81430; ?AddRef@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81430U)));
    return target(self);
}

// RVA 0x81460; ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81460U)));
    return target(self);
}

// RVA 0x81460; ?AddRef@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81460U)));
    return target(self);
}

// RVA 0x81474; ?ApplyModeChangeOnLaunchPreference@CModule@@QEAAXAEAW4ModeChangeOnLaunchType@@@Z; PDB internal.
inline void CModule_ApplyModeChangeOnLaunchPreference(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81474U)));
    target(self, p0);
}

// RVA 0x8149C; ?ApplyResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8149CU)));
    return target(self);
}

// RVA 0x81694; ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z; PDB internal.
inline void ATL_AtlCallTermFunc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81694U)));
    target(self, p0);
}

// RVA 0x81710; ?Attach@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81710U)));
    target(self, p0);
}

// RVA 0x81710; ?Attach@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXPEAUID3D12Fence@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81710U)));
    target(self, p0);
}

// RVA 0x81710; ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CComPtrBase_struct_IDXGIResource__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81710U)));
    target(self, p0);
}

// RVA 0x81710; ?Attach@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAXPEAUIDCompositionVisual@@@Z; PDB internal.
inline void ComPtr_struct_IDCompositionVisual__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81710U)));
    target(self, p0);
}

// RVA 0x8174C; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8174CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x818B8; ?ClearResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x818B8U)));
    return target(self);
}

// RVA 0x81960; ?CompatShimExists@CModule@@AEAA_NPEBD@Z; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimExists(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81960U)));
    return target(self, p0);
}

// RVA 0x819D0; ?CompatShimLoggingEnabled@CModule@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimLoggingEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x819D0U)));
    return target(self);
}

// RVA 0x81AFC; ?ConfigureRelativeSize@DCompositionInfo@CLazyModule@@CAJPEAUIVisual@Composition@UI@Windows@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_ConfigureRelativeSize(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81AFCU)));
    return target(p0);
}

// RVA 0x81BD0; ?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTCacheHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81BD0U)));
    return target(self, p0);
}

// RVA 0x81C10; ?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTGetCachedHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81C10U)));
    return target(self, p0);
}

// RVA 0x81C50; ?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTQueryAdapterInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81C50U)));
    return target(self, p0);
}

// RVA 0x81C90; ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z; PE export.
inline void global_DXGIDumpJournal(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81C90U)));
    target(p0);
}

// RVA 0x81D10; ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGIGetDebugInterface1Impl(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81D10U)));
    return target(p0, p1, p2);
}

// RVA 0x81DD4; ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z; PDB internal.
inline void global_DXGIOutputMessage(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, const void* p5) {
    using Fn = void (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81DD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x81ED8; ?DestroySprite@DCompositionInfo@CLazyModule@@AEAAX_N@Z; PDB internal.
inline void DCompositionInfo_DestroySprite(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81ED8U)));
    target(self, p0);
}

// RVA 0x81F90; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81F90U)));
    return target(self, p0);
}

// RVA 0x81FC0; ?DisconnectObject@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81FC0U)));
    return target(self, p0);
}

// RVA 0x81FE4; ?DoModeChangeOnLaunch@@YA_NPEAUCompatShimModeChangeInfo@@@Z; PDB internal.
[[nodiscard]] inline bool global_DoModeChangeOnLaunch(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81FE4U)));
    return target(p0);
}

// RVA 0x82268; ?ETWWrite@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82268U)));
    target(self);
}

// RVA 0x82644; ?EnsureDxDbMetadata@CModule@@QEAAXXZ; PDB internal.
inline void CModule_EnsureDxDbMetadata(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82644U)));
    target(self);
}

// RVA 0x826EC; ?EnsureSprite@DCompositionInfo@CLazyModule@@AEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_EnsureSprite(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x826ECU)));
    return target(self, p0);
}

// RVA 0x82890; ?EnsureStackSnapshot@?$DelegateTraits@$0?0@WRL@Microsoft@@SAXJ@Z; PDB internal.
inline void DelegateTraits_-1__EnsureStackSnapshot(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82890U)));
    target(p0);
}

// RVA 0x82940; ?FindAutoSRPackageInfo@@YAJPEADPEA_KPEAUPACKAGE_VERSION@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindAutoSRPackageInfo(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82940U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x82B30; ?FindPackagePathAndInfo@@YAJPEBGPEADPEA_KPEAUPACKAGE_VERSION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindPackagePathAndInfo(const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82B30U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x85054; ?GetExtensionProperties@@YAJPEBDPEAUDIRECTSR_EXT_PROPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetExtensionProperties(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85054U)));
    return target(p0, p1);
}

// RVA 0x85100; ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85100U)));
    return target(self, p0);
}

// RVA 0x851B0; ?GetLockCount@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851B0U)));
    return target(self);
}

// RVA 0x851C0; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851C0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x85220; ?GetMarshalSizeMax@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85220U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x85450; ?GetSwapChainByCompositionSurface@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChainByCompositionSurface(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85450U)));
    return target(self, p0);
}

// RVA 0x854D0; ?GetTargetForModeChangePref@@YAJIPEAH00@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTargetForModeChangePref(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x854D0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x859D0; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x859D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x85A30; ?GetUnmarshalClass@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAU74@@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85A30U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x85A90; ?GetWeakReference@?$weak_source@$00$00@impl@winrt@@UEAAHPEAPEAUIWeakReference@23@@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__GetWeakReference(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85A90U)));
    return target(self, p0);
}

// RVA 0x85ADC; ?HasAnyHdrOutputPaths@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_HasAnyHdrOutputPaths() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85ADCU)));
    return target();
}

// RVA 0x85E80; ?InitDedicatedMemoryForUMA@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitDedicatedMemoryForUMA(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85E80U)));
    target(self);
}

// RVA 0x85F24; ?InitPresentEffectsPackageVersion@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsPackageVersion(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F24U)));
    target(self);
}

// RVA 0x862B0; ?Invoke@?$delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHandler__class__3ed84069f14d54f4(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x862B0U)));
    return target(self, p0, p1);
}

// RVA 0x864FC; ?IsForceComposeDx11Enabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsForceComposeDx11Enabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x864FCU)));
    return target(self);
}

// RVA 0x8652C; ?IsPluggedIn@CModule@@QEAAEXZ; PDB internal.
[[nodiscard]] inline std::uint8_t CModule_IsPluggedIn(void* self) {
    using Fn = std::uint8_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8652CU)));
    return target(self);
}

// RVA 0x865B0; ?IsPresentEffectsPackagePresent@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsPresentEffectsPackagePresent(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x865B0U)));
    return target(self);
}

// RVA 0x86604; ?IsSelfhostModeEnabled@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsSelfhostModeEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86604U)));
    return target(self);
}

// RVA 0x8669C; ?IsSystemOrNonGameProcess@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsSystemOrNonGameProcess(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8669CU)));
    return target(self);
}

// RVA 0x868FC; ?IsUwpApp@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsUwpApp(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x868FCU)));
    return target(self);
}

// RVA 0x8695C; ?LoadEffects@CModule@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8695CU)));
    return target(self, p0);
}

// RVA 0x86DB0; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86DB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x86E10; ?MarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@2I2I@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86E10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x86F70; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_1a54307806944dfa(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86F70U)));
    return target(self, p0, p1);
}

// RVA 0x87010; ?QueryInterface@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_8998870e92d65a50(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87010U)));
    return target(self, p0, p1);
}

// RVA 0x87080; ?QueryInterface@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87080U)));
    return target(self, p0, p1);
}

// RVA 0x87110; ?QueryInterface@?$weak_source@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87110U)));
    return target(self, p0, p1);
}

// RVA 0x87170; ?QueryInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87170U)));
    return target(self, p0, p1);
}

// RVA 0x871AC; ?ReapplyLaunchMode@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ReapplyLaunchMode(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x871ACU)));
    return target(self);
}

// RVA 0x871F8; ?RegisterDetourCall@CModule@@QEAAXAEBUDetourCallInfo@@@Z; PDB internal.
inline void CModule_RegisterDetourCall(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x871F8U)));
    target(self, p0);
}

// RVA 0x872C0; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_c15dc4ec3f986276(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x872C0U)));
    return target(self);
}

// RVA 0x87330; ?Release@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_bcbab7ed2d41c354(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87330U)));
    return target(self);
}

// RVA 0x87400; ?Release@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87400U)));
    return target(self);
}

// RVA 0x87450; ?Release@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87450U)));
    return target(self);
}

// RVA 0x87480; ?Release@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87480U)));
    return target(self);
}

// RVA 0x874D0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x874D0U)));
    return target(self, p0);
}

// RVA 0x87500; ?ReleaseMarshalData@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87500U)));
    return target(self, p0);
}

// RVA 0x87524; ?RemoveAllComposition@DCompositionInfo@CLazyModule@@QEAAXXZ; PDB internal.
inline void DCompositionInfo_RemoveAllComposition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87524U)));
    target(self);
}

// RVA 0x875F8; ?RemoveAppCompatPolicy@@YAXPEAPEBGIPEBG@Z; PDB internal.
inline void global_RemoveAppCompatPolicy(const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x875F8U)));
    target(p0, p1, p2);
}

// RVA 0x878B0; ?RemoveComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_RemoveComposition(void* self, bool p0, void* p1) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x878B0U)));
    return target(self, p0, p1);
}

// RVA 0x88148; ?ResetCompatValues@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88148U)));
    target(self);
}

// RVA 0x881B0; ?Resolve@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881B0U)));
    return target(self, p0, p1);
}

// RVA 0x881F4; ?SafeDecrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeDecrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881F4U)));
    return target(self, p0);
}

// RVA 0x881F4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881F4U)));
    return target(self, p0);
}

// RVA 0x88220; ?SafeIncrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeIncrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88220U)));
    return target(self, p0);
}

// RVA 0x88220; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88220U)));
    return target(self, p0);
}

// RVA 0x88250; ?SetSwapChain@DCompositionInfo@CLazyModule@@AEAAJPEBVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_SetSwapChain(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88250U)));
    return target(self, p0);
}

// RVA 0x88440; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88440U)));
    return target(self);
}

// RVA 0x88440; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88440U)));
    return target(self);
}

// RVA 0x8844C; ?ShouldShowNotification@CModule@@QEAA_NKK@Z; PDB internal.
[[nodiscard]] inline bool CModule_ShouldShowNotification(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8844CU)));
    return target(self, p0, p1);
}

// RVA 0x8859C; ?ShowNotification@CModule@@QEAAXK@Z; PDB internal.
inline void CModule_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8859CU)));
    target(self, p0);
}

// RVA 0x88B10; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88B40; ?UnmarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x88B70; ?UpdateComposition@DCompositionInfo@CLazyModule@@QEAAJPEBVCDXGISwapChain@@PEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_UpdateComposition(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x891D0; ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_UpdateGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891D0U)));
    target(self, p0);
}

// RVA 0x897B0; ?UpdateHMDEmulationStatus@@YAJ_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_UpdateHMDEmulationStatus(bool p0) {
    using Fn = std::int32_t (*)(bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x897B0U)));
    return target(p0);
}

// RVA 0x89818; ?UpdateSystemPowerStatus@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_UpdateSystemPowerStatus(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89818U)));
    return target(self);
}

// RVA 0x89880; ?WindowedSwapEffectUpgradeWriteApplicableFlag@CModule@@QEAAXXZ; PDB internal.
inline void CModule_WindowedSwapEffectUpgradeWriteApplicableFlag(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89880U)));
    target(self);
}

// RVA 0x8AFC8; ?decrement_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_decrement_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFC8U)));
    return target(self);
}

// RVA 0x8AFD4; ?decrement_strong@?$weak_ref@$00$00@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__decrement_strong(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AFD4U)));
    return target(self);
}

// RVA 0x8B000; ?fallback_submit_threadpool_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_fallback_submit_threadpool_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B000U)));
    target(self, p0, p1);
}

// RVA 0x8B468; ?hresult_from_win32@impl@winrt@@YAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_hresult_from_win32(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B468U)));
    return target(self, p0);
}

// RVA 0x8B480; ?increment_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_increment_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B480U)));
    return target(self);
}

// RVA 0x8B494; ?make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@12@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_make_marshaler(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B494U)));
    return target(self, p0, p1);
}

// RVA 0x8B814; ?query_interface@implements_delegate_base@impl@winrt@@QEAAIAEBUguid@3@PEAPEAXPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@23@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_query_interface(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B814U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8B9C0; ?report_failed_invoke@impl@winrt@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool impl_report_failed_invoke(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8B9C0U)));
    return target(self);
}

// RVA 0x8BB50; ?resume_apartment_callback@impl@winrt@@YAHPEAUcom_callback_args@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_resume_apartment_callback(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BB50U)));
    return target(self, p0);
}

// RVA 0x8BC70; ?resume_background_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_resume_background_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BC70U)));
    target(self, p0, p1);
}

// RVA 0x8BF84; ?throw_last_error@winrt@@YAXAEBUslim_source_location@impl@1@@Z; PDB internal.
inline void winrt_throw_last_error(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BF84U)));
    target(self, p0);
}

// RVA 0x8C014; ?unconditional_release_ref@?$com_ptr@U?$weak_ref@$00$00@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__weak_ref_1__1____unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8C014U)));
    target(self);
}

// RVA 0x8E430; ??R<lambda_3064d8def775c34a153ac9d1100e8714>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory2@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_3064d8def775c34a153ac9d1100e8714__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E430U)));
    target(self, p0);
}

// RVA 0x8E488; ??R<lambda_5a9d584c5c1711b0b2473a68e2a5f072>@@QEBA@XZ; PDB internal.
inline void lambda_5a9d584c5c1711b0b2473a68e2a5f072__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E488U)));
    target(self);
}

// RVA 0x8EC50; ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EC50U)));
    return target(self);
}

// RVA 0x8EF14; ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CheckOcclusion(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EF14U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8F3A0; ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_CloseAdapters(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F3A0U)));
    target(self, p0, p1);
}

// RVA 0x8F410; ?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateExclusiveWindowlessSwapChain(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F410U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8F68C; ?CreateIndirectSwapChainWithLockOwnerImpl@CDXGIFactory@@AEAAJPEAUILockOwner@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainWithLockOwnerImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F68CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x8F80C; ?CreateOutputFromHandle@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAXPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateOutputFromHandle(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F80CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x8FA50; ?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDAFromHandle(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FA50U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8FAE0; ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FAE0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8FC20; ?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMFromHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FC20U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8FCB0; ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FCB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8FEE0; ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FEE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8FF00; ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF00U)));
    return target(self, p0);
}

// RVA 0x901E0; ?DumpProducer@CDXGIFactory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x901E0U)));
    return target(self);
}

// RVA 0x903BC; ?ETWWrite@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x903BCU)));
    target(self);
}

// RVA 0x905C0; ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x905C0U)));
    return target(self, p0, p1);
}

// RVA 0x90F50; ?GetCompatShimInfo@CDXGIFactory@@UEAAXPEAUDXGI_COMPATSHIM_INFO@@@Z; PDB internal.
inline void CDXGIFactory_GetCompatShimInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90F50U)));
    target(self, p0);
}

// RVA 0x90FF0; ?GetCreationFlags@CDXGIFactory@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90FF0U)));
    return target(self);
}

// RVA 0x91630; ?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDFlipOutput(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91630U)));
    return target(self);
}

// RVA 0x91650; ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91650U)));
    return target(self, p0, p1);
}

// RVA 0x91650; ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91650U)));
    return target(self, p0, p1);
}

// RVA 0x917F0; ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x917F0U)));
    return target(self, p0, p1);
}

// RVA 0x917F0; ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x917F0U)));
    return target(self, p0, p1);
}

// RVA 0x91860; ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x91900; ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91900U)));
    return target(self, p0, p1);
}

// RVA 0x919A0; ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z; PDB internal.
inline void CDXGIFactory_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x919A0U)));
    target(self, p0);
}

// RVA 0x919C0; ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x919C0U)));
    return target(self, p0);
}

// RVA 0x919D0; ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISurfaceDIBSection_Init(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x919D0U)));
    return target(self, p0, p1);
}

// RVA 0x91AEC; ?IsPowerSettingsForcingPowerSavingGpuPreference@CDXGIFactory@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIFactory_IsPowerSettingsForcingPowerSavingGpuPreference() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91AECU)));
    return target();
}

// RVA 0x91B40; ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91B40U)));
    return target(self);
}

// RVA 0x91B90; ?LOEnter@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91B90U)));
    target(self);
}

// RVA 0x91BB0; ?LOLeave@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91BB0U)));
    target(self);
}

// RVA 0x91BD0; ?LOTryEnter@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91BD0U)));
    return target(self);
}

// RVA 0x91BF0; ?LoadEffects@CDXGIFactory@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91BF0U)));
    return target(self, p0);
}

// RVA 0x91BFC; ?OnAltEnter@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_OnAltEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91BFCU)));
    target(self);
}

// RVA 0x92A30; ?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92A30U)));
    return target(self, p0, p1);
}

// RVA 0x92AF0; ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z; PDB internal.
inline void CDXGIFactory_RegistryAppOnHMDChangedCallback(bool p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(bool, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92AF0U)));
    target(p0, p1, p2);
}

// RVA 0x93250; ?ResetCompatValues@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93250U)));
    target(self);
}

// RVA 0x932A0; ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x932A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x93304; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93304U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x93520; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetP_4dbb826914651c27(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93520U)));
    return target(self, p0, p1);
}

// RVA 0x93550; ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__Set_693474253f7df377(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93550U)));
    return target(self, p0, p1);
}

// RVA 0x93580; ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93580U)));
    return target(self, p0, p1);
}

// RVA 0x935F4; ?Signal12@EffectsInfo@CDXGISwapChain@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void EffectsInfo_Signal12(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x935F4U)));
    target(self, p0);
}

// RVA 0x938D4; ?TryApplyPreference@?$consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference@UIDisplayMuxAppPreference@Internal@Display@Devices@Windows@winrt@@@impl@winrt@@QEBA@XZ; PDB internal.
inline void consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference_struct_winrt__a28cf32faf704ee3(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x938D4U)));
    target(self);
}

// RVA 0x93920; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93920U)));
    return target(self);
}

// RVA 0x93E10; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93E10U)));
    return target();
}

// RVA 0x946A4; ?unconditional_release_ref@?$com_ptr@UIApartmentShutdown@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_IApartmentShutdown__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x946A4U)));
    target(self);
}

// RVA 0x947E0; ??$?RAEAUansistring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUansistring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x947E0U)));
    return target(self, p0);
}

// RVA 0x94840; ??$?RAEAUstring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUstring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__string_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94840U)));
    return target(self, p0);
}

// RVA 0x948A0; ??$?RUsize_tag@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAUsize_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__size_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x948A0U)));
    return target(self, p0);
}

// RVA 0x948EC; ??$?RV?$nvp@AEAD@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAD@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x948ECU)));
    return target(self, p0);
}

// RVA 0x94978; ??$?RV?$nvp@AEAE@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAE@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94978U)));
    return target(self, p0);
}

// RVA 0x949CC; ??$?RV?$nvp@AEAN@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAN@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_double(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x949CCU)));
    return target(self, p0);
}

// RVA 0x94AB0; ??$?RV?$nvp@Uansistring_tag@tson@@@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@Uansistring_tag@tson@@@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AB0U)));
    return target(self, p0);
}

// RVA 0x94AE0; ??$?RV?$nvp@_N@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@_N@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_bool(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AE0U)));
    return target(self, p0);
}

// RVA 0x94DF4; ??$process@V?$nvp@AEAG@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAG@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_unsigned_short(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94DF4U)));
    target(self, p0);
}

// RVA 0x94E50; ??$process@V?$nvp@AEAJ@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAJ@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_long(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94E50U)));
    target(self, p0);
}

// RVA 0x94EA8; ??$process@V?$nvp@AEAUansistring_tag@tson@@@tson@@V?$nvp@AEAI@2@V?$nvp@AEAUstring_tag@tson@@@2@V12@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAUansistring_tag@tson@@@1@$$QEAV?$nvp@AEAI@1@$$QEAV?$nvp@AEAUstring_tag@tson@@@1@0@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_struct_tson__ansistring_tag_____class_ts_1ee86250abd8b594(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94EA8U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x95068; ??$push_back@E@write_buffer@tson@@QEAA_NAEBE@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_unsigned_char(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95068U)));
    return target(self, p0);
}

// RVA 0x95068; ??$push_back@W4archive_marker@details@tson@@@write_buffer@tson@@QEAA_NAEBW4archive_marker@details@1@@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_enum_tson__details__archive_marker(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95068U)));
    return target(self, p0);
}

// RVA 0x959DC; ?AddAppCompatHighDPIAwareRegKey@@YAXXZ; PDB internal.
inline void global_AddAppCompatHighDPIAwareRegKey() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x959DCU)));
    target();
}

// RVA 0x95A30; ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_AddUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95A30U)));
    target(p0);
}

// RVA 0x95AC0; ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95AC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x95ADC; ?CreateEffectsD3D12DeviceAndQueue@CDXGISwapChain@@AEAAJAEAUEffectsInfo@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateEffectsD3D12DeviceAndQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95ADCU)));
    return target(self, p0);
}

// RVA 0x9612C; ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_CreateFocusProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9612CU)));
    target(self, p0);
}

// RVA 0x96234; ?CreateFullscreenProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96234U)));
    target(self, p0);
}

// RVA 0x96390; ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateHybridFSSurfaces(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96390U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x967A8; ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N6@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9, bool p10, bool p11) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x967A8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11);
}

// RVA 0x968FC; ?DisableEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_DisableEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x968FCU)));
    target(self);
}

// RVA 0x96B00; ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z; PDB internal.
inline void CDXGISwapChain_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96B00U)));
    target(self, p0);
}

// RVA 0x96B14; ?EnsureInternalQueue@EffectsInfo@CDXGISwapChain@@QEAAJPEAVCD3D12Device@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t EffectsInfo_EnsureInternalQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96B14U)));
    return target(self, p0);
}

// RVA 0x96CE8; ?ExecuteEffect@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@PEAU2@0@Z; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ExecuteEffect(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96CE8U)));
    return target(self, p0, p1);
}

// RVA 0x96DAC; ?FLOAT_to_SRGB@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_FLOAT_to_SRGB(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96DACU)));
    return target(p0);
}

// RVA 0x96DF0; ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96DF0U)));
    return target(self, p0);
}

// RVA 0x96E70; ?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z; PDB internal.
inline void CDXGISwapChain_GetBufferLayoutInfoTest(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96E70U)));
    target(self, p0);
}

// RVA 0x971A0; ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x971A0U)));
    return target(self, p0, p1);
}

// RVA 0x97380; ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97380U)));
    return target(self, p0);
}

// RVA 0x973C0; ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x973C0U)));
    return target(self, p0);
}

// RVA 0x97400; ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z; PDB internal.
inline void CD3D12Device_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97400U)));
    target(self, p0, p1);
}

// RVA 0x97410; ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97410U)));
    return target(self, p0);
}

// RVA 0x97590; ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMonitorRect(const void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97590U)));
    return target(self, p0, p1);
}

// RVA 0x976D0; ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z; PDB internal.
inline void CDXGISwapChain_GetMultiplaneOverlayPriority(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x976D0U)));
    target(self, p0, p1);
}

// RVA 0x97770; ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97770U)));
    return target(self, p0, p1);
}

// RVA 0x97790; ?GetPresentationEffectsInfo@CDXGISwapChain@@UEAAXPEAUDXGI_PRESENT_EFFECTS_INFO@@@Z; PDB internal.
inline void CDXGISwapChain_GetPresentationEffectsInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97790U)));
    target(self, p0);
}

// RVA 0x97830; ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97830U)));
    return target(self, p0);
}

// RVA 0x97870; ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97870U)));
    return target(self, p0);
}

// RVA 0x97940; ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97940U)));
    return target(self, p0);
}

// RVA 0x97A00; ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97A00U)));
    return target(self, p0, p1);
}

// RVA 0x97B90; ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97B90U)));
    return target(self);
}

// RVA 0x97BA4; ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InternalUCQueryInterface(void* p0, const void* p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97BA4U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x97CA0; ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectUsingPrimaries(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97CA0U)));
    return target(self, p0);
}

// RVA 0x97D60; ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97D60U)));
    return target(self);
}

// RVA 0x97EBC; ?OnSettingsChanged@CDXGISwapChain@@QEAAXPEAUDX_DATABASE_SETTING_CHANGE_PAYLOAD@@_N@Z; PDB internal.
inline void CDXGISwapChain_OnSettingsChanged(void* self, void* p0, bool p1) {
    using Fn = void (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97EBCU)));
    target(self, p0, p1);
}

// RVA 0x98180; ?OpenResourceFor11On12@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@AEAU?$unique_usecntptr@UIDXGIResource@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_OpenResourceFor11On12(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98180U)));
    return target(self, p0, p1);
}

// RVA 0x982C0; ?PowerNotificationCallback@CDXGISwapChain@@CAKPEAXK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_PowerNotificationCallback(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x982C0U)));
    return target(p0, p1, p2);
}

// RVA 0x98360; ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98360U)));
    return target(self, p0, p1);
}

// RVA 0x9837C; ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReCreateSwapchainBufferForProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9837CU)));
    return target(self, p0);
}

// RVA 0x985CC; ?RegisterPowerNotificationCallback@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterPowerNotificationCallback(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x985CCU)));
    target(self);
}

// RVA 0x987A0; ?Release@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@AEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___30f933aee1d8adac(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x987A0U)));
    return target(self);
}

// RVA 0x98F10; ?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F10U)));
    target(self, p0);
}

// RVA 0x98F20; ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CPrepWin32Sentinel_RestoreDesktopMode(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98F20U)));
    target(self, p0);
}

// RVA 0x99024; ?SetEffectsPassthrough@CDXGISwapChain@@AEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetEffectsPassthrough(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99024U)));
    target(self, p0);
}

// RVA 0x990C0; ?SetLayoutSyncObject@CDXGISwapChain@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetLayoutSyncObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x990C0U)));
    return target(self, p0);
}

// RVA 0x991B0; ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x991B0U)));
    return target(self, p0, p1);
}

// RVA 0x992F8; ?ShouldForceCompose@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldForceCompose(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x992F8U)));
    return target(self);
}

// RVA 0x99368; ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldTerminateOnIndirectStall(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99368U)));
    return target(self);
}

// RVA 0x9941C; ?ShowNotification@CDXGISwapChain@@AEAAXK@Z; PDB internal.
inline void CDXGISwapChain_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9941CU)));
    target(self, p0);
}

// RVA 0x99428; ?SupportsDeferredWait@EffectsInfo@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool EffectsInfo_SupportsDeferredWait(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99428U)));
    return target(self);
}

// RVA 0x99440; ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99440U)));
    target(self);
}

// RVA 0x99460; ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99460U)));
    target(self);
}

// RVA 0x99480; ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99480U)));
    return target(self, p0, p1, p2);
}

// RVA 0x994B0; ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x994D4; ?UnregisterSettingsChangedCallbacks@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UnregisterSettingsChangedCallbacks(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994D4U)));
    target(self);
}

// RVA 0x995D4; ?UpdateAppStatus@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdateAppStatus(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x995D4U)));
    target(self);
}

// RVA 0x99760; ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UpdateEmulatedFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99760U)));
    return target(self, p0);
}

// RVA 0x9991C; ?advance@read_buffer@tson@@QEAAPEAEXZ; PDB internal.
[[nodiscard]] inline void* read_buffer_advance(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9991CU)));
    return target(self);
}

// RVA 0x99970; ?clear@?$vector_nothrow@Utest_flag@tip2@@@tip2@@QEAAXXZ; PDB internal.
inline void vector_nothrow_struct_tip2__test_flag__clear(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99970U)));
    target(self);
}

// RVA 0x99C30; ?deserialize@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEAVinput_archive@tson@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___866ae4adfac5016a(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99C30U)));
    target(self, p0);
}

// RVA 0x99CAC; ?end_update@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__end_update(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99CACU)));
    target(self);
}

// RVA 0x99E50; ?evaluate@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXXZ; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___dcb62e8091e7a718(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99E50U)));
    target(self);
}

// RVA 0x99E64; ?evaluate@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99E64U)));
    target(self);
}

// RVA 0x99ED0; ?evaluate@_tip_DxgiEffectsTipTest@DxgiTipTests@@QEAAXXZ; PDB internal.
inline void tip_DxgiEffectsTipTest_evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99ED0U)));
    target(self);
}

// RVA 0x9A240; ?evaluate_flags@details@tip2@@YA_NAEBVtest_state@2@PEBUtest_requirement@2@11@Z; PDB internal.
[[nodiscard]] inline bool details_evaluate_flags(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = bool (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A240U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x9A308; ?find_flags_match@details@tip2@@YAPEBUtest_requirement@2@AEBVtest_state@2@PEBU32@_N@Z; PDB internal.
[[nodiscard]] inline const void* details_find_flags_match(void* self, const void* p0, const void* p1, bool p2) {
    using Fn = const void* (*)(void*, const void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A308U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9A35C; ?finish@output_archive@tson@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_archive_finish(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A35CU)));
    return target(self);
}

// RVA 0x9A3D0; ?finishNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_finishNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A3D0U)));
    target(self);
}

// RVA 0x9A550; ?on_result@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXAEAUTipReportingInfo@@@Z; PDB internal.
inline void shared_data_0__0__0__on_result(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A550U)));
    target(self, p0);
}

// RVA 0x9A624; ?push_node@input_archive@tson@@AEAAXXZ; PDB internal.
inline void input_archive_push_node(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A624U)));
    target(self);
}

// RVA 0x9A69C; ?reason_string@details@tip2@@YAPEBDPEBD@Z; PDB internal.
[[nodiscard]] inline const void* details_reason_string(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A69CU)));
    return target(self, p0);
}

// RVA 0x9A7F8; ?reset@?$unique_usecntptr@UID3D11DeviceContext5@@@@QEAAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11DeviceContext5__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A7F8U)));
    target(self, p0);
}

// RVA 0x9A7F8; ?reset@?$unique_usecntptr@UID3D11Fence@@@@QEAAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11Fence__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A7F8U)));
    target(self, p0);
}

// RVA 0x9A870; ?save_nothrow@tson@@YAXAEAVoutput_archive@1@AEAUtest_flag@tip2@@@Z; PDB internal.
inline void tson_save_nothrow(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A870U)));
    target(self, p0, p1);
}

// RVA 0x9AD70; ?search@input_archive@tson@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_archive_search(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AD70U)));
    return target(self);
}

// RVA 0x9B2CC; ?startNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_startNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B2CCU)));
    target(self);
}

// RVA 0x9B308; ?top@?$stack@W4node_type@output_archive@tson@@@details@tson@@QEAAAEAW4node_type@output_archive@3@XZ; PDB internal.
[[nodiscard]] inline void* stack_enum_tson__output_archive__node_type__top(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B308U)));
    return target(self);
}

// RVA 0x9B380; ?write_name@output_archive@tson@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_archive_write_name(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B380U)));
    return target(self, p0);
}

// RVA 0x9B9C0; ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass_ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B9C0U)));
    return target(self, p0);
}

// RVA 0x9BB70; ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BB70U)));
    return target(self, p0);
}

// RVA 0x9BBA0; ?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BBA0U)));
    return target(self, p0);
}

// RVA 0x9BBC0; ?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BBC0U)));
    return target(self, p0);
}

// RVA 0x9BBE0; ?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BBE0U)));
    return target(self, p0, p1);
}

// RVA 0x9BC00; ?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9BC20; ?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC20U)));
    return target(self, p0, p1);
}

// RVA 0x9BC50; ?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC50U)));
    return target(self, p0);
}

// RVA 0x9BC70; ?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC70U)));
    return target(self, p0);
}

// RVA 0x9BC90; ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC90U)));
    return target(self, p0);
}

// RVA 0x9BD70; ?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BD70U)));
    return target(self, p0);
}

// RVA 0x9BDD0; ?SetPlaneFlipAwaySignals@CDXGISwapChain@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BDD0U)));
    return target(self, p0, p1);
}

// RVA 0x9BF30; ?SetPlaneFlipAwaySignals@CDXGISwapChainDWMLegacy@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BF30U)));
    return target(self, p0, p1);
}

// RVA 0x9BF50; ?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BF50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9BF70; ?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BF70U)));
    return target(self, p0, p1);
}

// RVA 0x9BFB0; ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BFB0U)));
    return target(self, p0, p1);
}

// RVA 0x9C0A0; ?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C0A0U)));
    return target(self, p0, p1);
}

// RVA 0x9C1C8; ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t VideoMemoryBudgetModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C1C8U)));
    return target(self);
}

// RVA 0x9C298; ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool StereoModuleData_IsStereoEnabledInternal() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C298U)));
    return target();
}

// RVA 0x9C2F0; ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C2F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9C3B0; ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C3B0U)));
    return target(self, p0, p1);
}

// RVA 0x9C440; ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z; PDB internal.
inline void CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C440U)));
    target(self, p0, p1);
}

// RVA 0x9C4B0; ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C4B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9C550; ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C550U)));
    return target(self, p0, p1);
}

// RVA 0x9C6BC; ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterWindowMessageA(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C6BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9C710; ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z; PDB internal.
inline void CDXGIFactory_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C710U)));
    target(self, p0);
}

// RVA 0x9C900; ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C900U)));
    target(self, p0);
}

// RVA 0x9C980; ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C980U)));
    target(self, p0);
}

// RVA 0x9C9E0; ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C9E0U)));
    target(self);
}

// RVA 0x9CA20; ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CA20U)));
    target(self, p0);
}

// RVA 0x9D850; ?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_Abandon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D850U)));
    return target(self);
}

// RVA 0x9D890; ?AcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer12(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D890U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9D9B0; ?AddBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9B0U)));
    return target(self, p0);
}

// RVA 0x9DB40; ?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DB40U)));
    return target(self, p0);
}

// RVA 0x9DD08; ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAXPEAPEAUID3D12Resource@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Create(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DD08U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9E300; ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E300U)));
    return target(p0);
}

// RVA 0x9E5EC; ?DoesDeviceSupportWddm2@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_DoesDeviceSupportWddm2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E5ECU)));
    return target(self);
}

// RVA 0x9E654; ?FindTableSlot12@CDXGIIndirectSwapChain@@AEAA_NPEAUID3D12Resource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot12(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E654U)));
    return target(self, p0, p1);
}

// RVA 0x9E698; ?FindTableSlot@CDXGIIndirectSwapChain@@AEAA_NPEAUIDXGIResource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E698U)));
    return target(self, p0, p1);
}

// RVA 0x9E910; ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGILightweightDevice_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E910U)));
    return target(self);
}

// RVA 0x9E9C0; ?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGIIndirectSwapChain_GetHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E9C0U)));
    return target(self);
}

// RVA 0x9E9CC; ?ProcessAcquire@CDXGIIndirectSwapChain@@AEAAJPEAU_D3DKMT_ACQUIRESWAPCHAIN@@PEAIPEAPEAUIDXGIResource@@PEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K5@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ProcessAcquire(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E9CCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9EE20; ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EE20U)));
    return target(self, p0, p1);
}

// RVA 0x9EE60; ?ReleaseAndAcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer12(void* self, std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EE60U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9F030; ?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ; PDB internal.
inline void CDXGILightweightDevice_ReleaseFromSwapChain(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F030U)));
    target(self);
}

// RVA 0x9F0D0; ?RemoveBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F0D0U)));
    return target(self, p0);
}

// RVA 0x9F1C0; ?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F1C0U)));
    return target(self, p0);
}

// RVA 0x9F340; ?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput_2(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F340U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9F3B0; ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_StopIndirectDisplaySession(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F3B0U)));
    target(self, p0, p1);
}

// RVA 0x9F420; ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F420U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9FB70; ?LogCompatShimModeChangeInfo@CDXGITelemetryHelper@@QEAAXAEBUCompatShimModeChangeInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatShimModeChangeInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FB70U)));
    target(self, p0);
}

// RVA 0x9FCD0; ?LogCompatString@CDXGITelemetryHelper@@QEAAXPEBD@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatString(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FCD0U)));
    target(self, p0);
}

// RVA 0x9FD74; ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FD74U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9FDB4; ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FDB4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0xA03D8; ?LogFullscreenPresentInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUFullscreenPresentInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogFullscreenPresentInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA03D8U)));
    target(self, p0, p1);
}

// RVA 0xA0848; ?LogHybridScanOutInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUHybridScanOutTelemetryInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogHybridScanOutInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0848U)));
    target(self, p0, p1);
}

// RVA 0xA09A0; ?LogTakeOwnershipCall@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogTakeOwnershipCall(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA09A0U)));
    target(self);
}

// RVA 0xA1770; ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1770U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA17A0; ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA17A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA1908; ?CreateInstance@?$CUseCountedObject@VCD3D12Fence@@@@SAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1908U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA19A0; ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA19A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA19FC; ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA19FCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA21F0; ?Flush@CD3D12Device@@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA21F0U)));
    return target(self, p0);
}

// RVA 0xA2230; ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2230U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA22C0; ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetEvictionPriority(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA22C0U)));
    return target(self, p0);
}

// RVA 0xA22C0; ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA22C0U)));
    return target(self, p0);
}

// RVA 0xA22D0; ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA22D0U)));
    return target(self, p0);
}

// RVA 0xA2310; ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2310U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2350; ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2350U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2390; ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2390U)));
    return target(self, p0);
}

// RVA 0xA23B0; ?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA23B0U)));
    return target(self, p0, p1);
}

// RVA 0xA23D0; ?IsXBOX@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA23D0U)));
    return target(self);
}

// RVA 0xA2450; ?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2450U)));
    return target(self, p0, p1);
}

// RVA 0xA24D8; ?OpenSharedResource1Extended@CD3D12Device@@QEAAJPEAXIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1Extended(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA24D8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA2630; ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2630U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA26D0; ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA26D0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA271C; ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentExtended(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA271CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xA2CE0; ?QueryInterface@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SwapChainAssistant_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2CE0U)));
    return target(self, p0, p1);
}

// RVA 0xA2DB0; ?RemoveDevice@CD3D12Device@@UEAAXJ@Z; PDB internal.
inline void CD3D12Device_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2DB0U)));
    target(self, p0);
}

// RVA 0xA2DF0; ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2DF0U)));
    return target(self);
}

// RVA 0xA2E10; ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2E10U)));
    return target(self);
}

// RVA 0xA2E20; ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2E20U)));
    return target(self);
}

// RVA 0xA2E40; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2E40U)));
    return target(self);
}

// RVA 0xA2E80; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2E80U)));
    return target(self);
}

// RVA 0xA2EC0; ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2EC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA2F10; ?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandleInternal(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2F10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA2F40; ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2F40U)));
    return target(self, p0);
}

// RVA 0xA2FA0; ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2FA0U)));
    return target(self, p0, p1);
}

// RVA 0xA2FC0; ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2FC0U)));
    return target(self, p0, p1);
}

// RVA 0xA2FF0; ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA3090; ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3090U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA3110; ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3110U)));
    return target(self, p0, p1);
}

// RVA 0xA3A40; ?AttachHelper@@YAJPEBD0PEAPEAXPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_AttachHelper(const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3A40U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA3ADC; ?DetachHelper@@YAXPEBDPEAPEAXPEAX@Z; PDB internal.
inline void global_DetachHelper(const void* p0, void* p1, void* p2) {
    using Fn = void (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3ADCU)));
    target(p0, p1, p2);
}

// RVA 0xA3B20; ?My_EnumDisplaySettingsA@@YAHPEBDKPEAU_devicemodeA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsA(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3B20U)));
    return target(p0, p1, p2);
}

// RVA 0xA3B40; ?My_EnumDisplaySettingsExA@@YAHPEBDKPEAU_devicemodeA@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExA(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3B40U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA3DD0; ?My_EnumDisplaySettingsExW@@YAHPEBGKPEAU_devicemodeW@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExW(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3DD0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA4070; ?My_EnumDisplaySettingsW@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsW(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4070U)));
    return target(p0, p1, p2);
}

// RVA 0xA4090; ?My_GetDC@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* global_My_GetDC(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4090U)));
    return target(p0);
}

// RVA 0xA40E0; ?My_QueryDisplayConfig@@YAJIPEAIPEAUDISPLAYCONFIG_PATH_INFO@@0PEAUDISPLAYCONFIG_MODE_INFO@@PEAW4DISPLAYCONFIG_TOPOLOGY_ID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_QueryDisplayConfig(std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA40E0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA4188; ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORD(void* p0, const void* p1, void* p2) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4188U)));
    return target(p0, p1, p2);
}

// RVA 0xA4208; ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORDPresentAndNonZero(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4208U)));
    return target(p0, p1);
}

// RVA 0xA4280; ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z; PDB internal.
inline void global_WaitCallback(void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4280U)));
    target(p0, p1, p2, p3);
}

// RVA 0xA42A4; ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z; PDB internal.
inline void global_WaitWorker(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA42A4U)));
    target(p0, p1);
}

// RVA 0xA43E0; ?DwmUpdateProxyWindow@@YAXPEAUHWND__@@0@Z; PDB internal.
inline void global_DwmUpdateProxyWindow(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA43E0U)));
    target(p0, p1);
}

// RVA 0xA443C; ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_PromoteWindowHelper(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA443CU)));
    return target(self, p0);
}

// RVA 0xA4570; ?ShouldExitThread@ProxyWindow@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ProxyWindow_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA4570U)));
    return target(self);
}

// RVA 0xABC90; ?AddRef@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABC90U)));
    return target(self);
}

// RVA 0xABD30; ?CheckSupport@CHDRConverter@@SAJPEAUDXGI_EFFECT_DATA_TONEMAPPER_IN@@PEAUDXGI_EFFECT_DATA_TONEMAPPER_OUT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_CheckSupport(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABD30U)));
    return target(p0, p1, p2);
}

// RVA 0xABEB8; ?Cleanup@CHDRConverter@@AEAAX_N@Z; PDB internal.
inline void CHDRConverter_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABEB8U)));
    target(self, p0);
}

// RVA 0xABF90; ?CreateEffect@AutoHDR@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHDR_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABF90U)));
    return target(self, p0, p1);
}

// RVA 0xAC01C; ?DetermineOutputFormat@CHDRConverter@@AEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DetermineOutputFormat(void* self, void* p0, std::uint32_t p1, void* p2, const void* p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC01CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xAC170; ?DeterminePaperWhiteNits@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DeterminePaperWhiteNits(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC170U)));
    return target(self, p0);
}

// RVA 0xAC260; ?Flush@CHDRConverter@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC260U)));
    return target(self);
}

// RVA 0xAC2AC; ?GetCompensatedMaxLuminance@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_GetCompensatedMaxLuminance(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC2ACU)));
    return target(self, p0);
}

// RVA 0xAC534; ?InitializeInternal@CHDRConverter@@AEAAJPEAUIUnknown@@AEBW4DXGI_FORMAT@@1I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_InitializeInternal(void* self, void* p0, const void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC534U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xACA28; ?OnPaperWhiteBrightnessChange@CHDRConverter@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnPaperWhiteBrightnessChange(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACA28U)));
    return target(self);
}

// RVA 0xACCA4; ?OnStrengthChange@CHDRConverter@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnStrengthChange(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACCA4U)));
    return target(self, p0);
}

// RVA 0xACD50; ?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACD50U)));
    return target(self, p0, p1);
}

// RVA 0xACD50; ?QueryInterface@CSREffect@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACD50U)));
    return target(self, p0, p1);
}

// RVA 0xACDC8; ?ReadAutoHDRRegConfig@CHDRConverter@@CAXPEA_NPEAW4MAXTVNITS@@PEAUSCREEN_SPLIT_MODES_VALUE@@@Z; PDB internal.
inline void CHDRConverter_ReadAutoHDRRegConfig(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACDC8U)));
    target(p0, p1, p2);
}

// RVA 0xACE20; ?Release@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACE20U)));
    return target(self);
}

// RVA 0xACE70; ?Reset@CHDRConverter@@UEAAXXZ; PDB internal.
inline void CHDRConverter_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACE70U)));
    target(self);
}

// RVA 0xADA94; ?CheckSupport@CHDRConverterDx12@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADA94U)));
    return target(p0);
}

// RVA 0xADB10; ?Cleanup@CHDRConverterDx12@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADB10U)));
    target(self, p0);
}

// RVA 0xADB90; ?Cleanup@CRenderPassQuad@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADB90U)));
    target(self, p0);
}

// RVA 0xADC50; ?Cleanup@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilderDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADC50U)));
    target(self, p0);
}

// RVA 0xADDA0; ?Cleanup@WaitableFence@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADDA0U)));
    target(self, p0);
}

// RVA 0xADDE8; ?Create3DLutResource@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Create3DLutResource(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADDE8U)));
    return target(self, p0);
}

// RVA 0xADEFC; ?CreateCBSRDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADEFCU)));
    return target(self);
}

// RVA 0xAE16C; ?CreateConstantBuffer@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_CreateConstantBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE16CU)));
    return target(self, p0);
}

// RVA 0xAE2D8; ?CreateRenderTargetDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE2D8U)));
    return target(self);
}

// RVA 0xAE404; ?CreateRootSignatureHelper@@YAJPEAUID3D12Device4@@AEAUCD3DX12_VERSIONED_ROOT_SIGNATURE_DESC@@PEAPEAUID3D12RootSignature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRootSignatureHelper(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE404U)));
    return target(p0, p1, p2);
}

// RVA 0xAEE64; ?Initialize@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Initialize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEE64U)));
    return target(self, p0, p1);
}

// RVA 0xAF620; ?Initialize@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF620U)));
    return target(self, p0);
}

// RVA 0xAF6D0; ?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF6D0U)));
    return target(self, p0, p1);
}

// RVA 0xAF750; ?UpdateShaderResource@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_NPEBUHDRConvertCb@@@Z; PDB internal.
inline void CShaderResourceBuilderDx12_UpdateShaderResource(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF750U)));
    target(self, p0, p1);
}

// RVA 0xAF810; ?WaitForAll@CHDRConverterDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF810U)));
    return target(self);
}

// RVA 0xAFF50; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@AEAV?$CComPtr@UID3D11InputLayout@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFF50U)));
    return target(self, p0);
}

// RVA 0xAFF50; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@AEAV?$CComPtr@UID3D11PixelShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFF50U)));
    return target(self, p0);
}

// RVA 0xAFF50; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@AEAV?$CComPtr@UID3D11SamplerState@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFF50U)));
    return target(self, p0);
}

// RVA 0xAFF50; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@AEAV?$CComPtr@UID3D11VertexShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFF50U)));
    return target(self, p0);
}

// RVA 0xAFF98; ?CheckSupport@CHDRConverterDx11@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFF98U)));
    return target(p0);
}

// RVA 0xB00E0; ?Cleanup@CHDRConverterDx11@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx11_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB00E0U)));
    target(self, p0);
}

// RVA 0xB0120; ?Cleanup@CRenderPassQuad@RenderPassDx11@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0120U)));
    target(self, p0);
}

// RVA 0xB0D10; ?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0D10U)));
    return target(self, p0, p1);
}

// RVA 0xB0DB0; ?WaitForAll@CHDRConverterDx11@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0DB0U)));
    return target(self);
}

// RVA 0xB0DF8; ?WaitForAll@CRenderPassQuad@RenderPassDx11@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0DF8U)));
    return target(self);
}

// RVA 0xB166C; ?UnregisterCallback@CPaperWhiteBrightnessListener@@AEAAXK@Z; PDB internal.
inline void CPaperWhiteBrightnessListener_UnregisterCallback(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB166CU)));
    target(self, p0);
}

// RVA 0xB2104; ?Cleanup@CSREffect@@AEAAX_N@Z; PDB internal.
inline void CSREffect_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2104U)));
    target(self, p0);
}

// RVA 0xB2190; ?CreateEffect@SREffect@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SREffect_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2190U)));
    return target(self, p0, p1);
}

// RVA 0xB22AC; ?EnsureSRConfig@@YAXXZ; PDB internal.
inline void global_EnsureSRConfig() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB22ACU)));
    target();
}

// RVA 0xB2530; ?Execute@CSREffect@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2530U)));
    return target(self, p0);
}

// RVA 0xB2670; ?Flush@CSREffect@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2670U)));
    return target(self);
}

// RVA 0xB2D60; ?IsPassthrough@CSREffect@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2D60U)));
    return target(self);
}

// RVA 0xB2DA0; ?Release@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2DA0U)));
    return target(self);
}

// RVA 0xB2E80; ?Reset@CSREffect@@UEAAXXZ; PDB internal.
inline void CSREffect_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2E80U)));
    target(self);
}

// RVA 0xB2E90; ?SetPassthrough@CSREffect@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2E90U)));
    return target(self, p0);
}

// RVA 0xB2EEC; ?UpdateStatusCB@CSREffect@@AEAAJPEAUIDXGIResource@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_UpdateStatusCB(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB2EECU)));
    return target(self, p0, p1);
}

// RVA 0xB4394; ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ; PDB internal.
inline void CDSRProvider_CacheExtensionDllPath(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4394U)));
    target(self);
}

// RVA 0xB45E4; ?CacheVariantInfo@CDSRProvider@SREffectRenderPassDx12@@IEAAJPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_CacheVariantInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB45E4U)));
    return target(self, p0);
}

// RVA 0xB4E00; ?Cleanup@CSREffectDx12@@UEAAX_N@Z; PDB internal.
inline void CSREffectDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4E00U)));
    target(self, p0);
}

// RVA 0xB4F58; ?Cleanup@CShaderRenderPass@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderRenderPass_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4F58U)));
    target(self, p0);
}

// RVA 0xB5028; ?Cleanup@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilder_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5028U)));
    target(self, p0);
}

// RVA 0xB51A4; ?Cleanup@WaitableFence@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB51A4U)));
    target(self, p0);
}

// RVA 0xB51EC; ?CopyResourceHelper@@YAXPEAUID3D12GraphicsCommandList@@PEAUID3D12Resource@@1PEBUtagRECT@@II@Z; PDB internal.
inline void global_CopyResourceHelper(void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB51ECU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xB5300; ?CreateCBSRDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5300U)));
    return target(self);
}

// RVA 0xB54D0; ?CreateOverlayResource@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateOverlayResource(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB54D0U)));
    return target(self);
}

// RVA 0xB56EC; ?CreateRenderTargetDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB56ECU)));
    return target(self);
}

// RVA 0xB5818; ?CreateResources@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateResources(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5818U)));
    return target(self, p0);
}

// RVA 0xB5B6C; ?DeviceSupportsCrossAdapterRT@@YA_NPEAUID3D12Device@@@Z; PDB internal.
[[nodiscard]] inline bool global_DeviceSupportsCrossAdapterRT(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5B6CU)));
    return target(p0);
}

// RVA 0xB5BE4; ?EnsureRenderResourceForNode@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5BE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB5D40; ?Execute@CSREffectDx12@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5D40U)));
    return target(self, p0);
}

// RVA 0xB5DAC; ?Execute@CShaderRenderPass@SREffectRenderPassDx12@@QEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_Execute(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5DACU)));
    return target(self, p0, p1);
}

// RVA 0xB7BDC; ?GetAspectRatioCorrectDimensions@@YAXAEBI000PEAUtagRECT@@@Z; PDB internal.
inline void global_GetAspectRatioCorrectDimensions(const void* p0, const void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7BDCU)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xB7E88; ?GetCurrentOverlay@CShaderRenderPass@SREffectRenderPassDx12@@AEAAPEBUDDSData@@XZ; PDB internal.
[[nodiscard]] inline const void* CShaderRenderPass_GetCurrentOverlay(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7E88U)));
    return target(self);
}

// RVA 0xB7F58; ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetDSRDevice(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7F58U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB822C; ?GetDSRDeviceFactory@@YAJPEAPEAUID3D12DSRDeviceFactory@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDSRDeviceFactory(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB822CU)));
    return target(p0);
}

// RVA 0xB8520; ?GetExtOutputData@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_GetExtOutputData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8520U)));
    return target(self, p0, p1);
}

// RVA 0xB88BC; ?GetInputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetInputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB88BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB891C; ?GetOutputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOutputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB891CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB897C; ?GetOverlayResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJPEBUDDSData@@PEAUID3D12GraphicsCommandList@@PEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOverlayResNoRef(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB897CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8B44; ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@AEBUSRSwapChainInfo@2@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetSRDesc(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8B44U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8F94; ?GetSrcFormatIntNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetSrcFormatIntNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8F94U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB94C0; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_COMMON_IN@@AEAUDXGI_EFFECT_DATA_COMMON_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB94C0U)));
    return target(self, p0, p1);
}

// RVA 0xB95E0; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB95E0U)));
    return target(self, p0, p1);
}

// RVA 0xBA448; ?Initialize@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA448U)));
    return target(self, p0);
}

// RVA 0xBA4F0; ?InitializeCommon@CSREffectDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeCommon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA4F0U)));
    return target(self);
}

// RVA 0xBA750; ?InitializeSREngine@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@PEAPEAUIDSRSuperResEngine@@PEAPEAUIDSRSuperResUpscaler@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeSREngine(void* self, const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA750U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xBAB40; ?IsFallbackSR@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsFallbackSR(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBAB40U)));
    return target(self);
}

// RVA 0xBAB50; ?IsPassthrough@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsPassthrough(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBAB50U)));
    return target(self);
}

// RVA 0xBB1E4; ?RectCoversBox@@YA_NAEBUtagRECT@@HHH@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversBox(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = bool (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB1E4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xBB340; ?SetPassthrough@CSREffectDx12@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB340U)));
    return target(self, p0);
}

// RVA 0xBB3C0; ?SignalFence@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB3C0U)));
    return target(self, p0);
}

// RVA 0xBB420; ?UpdateConstantBuffer@CSREffectDx12@@UEAAJPEBUSRConstantBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_UpdateConstantBuffer(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB420U)));
    return target(self, p0);
}

// RVA 0xBB4D0; ?UpdateShaderResource@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAXPEBUSRConstantBuffer@@@Z; PDB internal.
inline void CShaderResourceBuilder_UpdateShaderResource(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB4D0U)));
    target(self, p0);
}

// RVA 0xBB7E0; ?WaitForAll@CSREffectDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB7E0U)));
    return target(self);
}

// RVA 0xBB89C; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJAEB_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB89CU)));
    return target(self, p0);
}

// RVA 0xBB938; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB938U)));
    return target(self);
}

// RVA 0xBB948; ?WaitOnGPU@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnGPU(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB948U)));
    return target(self, p0);
}

// RVA 0xBB9A0; ?WriteResourceToDisk@@YAJPEAUID3D12Resource@@IIPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteResourceToDisk(void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB9A0U)));
    return target(p0, p1, p2, p3);
}

} // namespace windissect_calls
