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
if (live_timestamp != 4165122553U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "f777789c1e5d7a64f3fcfebbda9623df5c0cf8b178c89c78974aa0b5fbeaac30"; }

// RVA 0x2958; ?CreateWindowedProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2958U)));
    target(self, p0);
}

// RVA 0x2DAC; ?SetPrimaryDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetPrimaryDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DACU)));
    target(self, p0);
}

// RVA 0x2E10; ?SetBufferDesc@ProxyFlipInfo@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void ProxyFlipInfo_SetBufferDesc(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E10U)));
    target(self, p0);
}

// RVA 0x2E64; ?AddUse@?$unique_usecntptr@UIDXGIFenceInternal@@@@AEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E64U)));
    target(self, p0);
}

// RVA 0x2E64; ?AddUse@?$unique_usecntptr@UIDXGIResource@@@@AEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIResource__AddUse(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E64U)));
    target(self, p0);
}

// RVA 0x2EC4; ?Init@StereoModuleData@@QEAAXPEA_N0@Z; PDB internal.
inline void StereoModuleData_Init(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC4U)));
    target(self, p0, p1);
}

// RVA 0x32FC; ?InitCrossAdapterFence@CDXGISwapChain@@AEAAJAEAUCrossAdapterFence@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitCrossAdapterFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32FCU)));
    return target(self, p0);
}

// RVA 0x3404; ?GetCrossAdapterFenceFlags@CDXGISwapChain@@AEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCrossAdapterFenceFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3404U)));
    return target(self);
}

// RVA 0x3480; ?CreateWindowedProxyWorker@CDXGISwapChain@@IEAAXPEBIIAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CreateWindowedProxyWorker(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3480U)));
    target(self, p0, p1, p2);
}

// RVA 0x36B4; ?CreateProxyFlipHelper@CDXGISwapChain@@AEAAJPEBUDXGI_SURFACE_DESC@@IIIIIPEAXPEBIPEAPEAUIDXGIResource@@_N4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateProxyFlipHelper(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, void* p6, const void* p7, void* p8, bool p9, bool p10) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36B4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10);
}

// RVA 0x3B98; ?DestroyWindowedProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyWindowedProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B98U)));
    target(self);
}

// RVA 0x3C98; ?ReleaseRedirectionSurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseRedirectionSurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C98U)));
    target(self);
}

// RVA 0x3D48; ??4?$unique_usecntptr@UIDXGIResource@@@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* unique_usecntptr_struct_IDXGIResource__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D48U)));
    return target(self, p0);
}

// RVA 0x3DA4; ??R?$unique_usecntptr_deleter@UIDXGIFenceInternal@@@@QEBAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIFenceInternal__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DA4U)));
    target(self, p0);
}

// RVA 0x3DA4; ??R?$unique_usecntptr_deleter@UIDXGIResource@@@@QEBAXPEAUIDXGIResource@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_IDXGIResource__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DA4U)));
    target(self, p0);
}

// RVA 0x3E3C; ?GetStereoConfigDefaultValue@@YAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetStereoConfigDefaultValue() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E3CU)));
    return target();
}

// RVA 0x3F34; ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ; PDB internal.
inline void CDXGIMutexInSeparateThread_DestroyMutex(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F34U)));
    target(self);
}

// RVA 0x3F6C; ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_DllMainInt(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F6CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x44D0; ?Register@CDXGITelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGITelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D0U)));
    return target(self);
}

// RVA 0x4500; ?Register@CTelemetryHelper@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTelemetryHelper_Register(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4500U)));
    return target(self);
}

// RVA 0x4668; ?DeInit@AdapterEnumModuleData@@QEAAXXZ; PDB internal.
inline void AdapterEnumModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4668U)));
    target(self);
}

// RVA 0x47A4; ?DeInit@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_DeInit(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47A4U)));
    target(self);
}

// RVA 0x49E0; ?RegisterHardwareContentProtectionTeardownStatusEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E0U)));
    return target(self, p0, p1);
}

// RVA 0x4B8C; ?Init@HardwareContentProtectionTeardownModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HardwareContentProtectionTeardownModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B8CU)));
    return target(self);
}

// RVA 0x4D74; ?Dupe@NotificationRecord@NotificationRegistry@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Dupe(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D74U)));
    return target(self);
}

// RVA 0x4F40; ?RegisterAdaptersChangedEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterAdaptersChangedEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F40U)));
    return target(self, p0, p1);
}

// RVA 0x4FD0; ?Init@AdapterEnumModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t AdapterEnumModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD0U)));
    return target(self);
}

// RVA 0x54F0; ?IsStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54F0U)));
    return target(self);
}

// RVA 0x5680; ?UnregisterAdaptersChangedEvent@CDXGIFactory@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_UnregisterAdaptersChangedEvent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5680U)));
    return target(self, p0);
}

// RVA 0x56E4; ?RegisterEvent@NotificationRegistry@@QEAAJPEAX_NPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterEvent(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5910; ?Release@CrossAdapterFence@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CrossAdapterFence_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5910U)));
    target(self);
}

// RVA 0x5984; ?Close@SafeHANDLE@@QEAAXXZ; PDB internal.
inline void SafeHANDLE_Close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5984U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UIDXGIDeviceInternal3@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIDeviceInternal3__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UIDXGIFenceInternal@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIFenceInternal__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UIDXGIIndirectSwapChain@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGIIndirectSwapChain__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59B4; ?Release@?$CComPtrBase@UIDXGILightweightDevice@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_IDXGILightweightDevice__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59B4U)));
    target(self);
}

// RVA 0x59E0; ?reset@?$unique_usecntptr@UIDXGIFenceInternal@@@@QEAAXPEAUIDXGIFenceInternal@@@Z; PDB internal.
inline void unique_usecntptr_struct_IDXGIFenceInternal__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59E0U)));
    target(self, p0);
}

// RVA 0x5A80; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A80U)));
    target(self);
}

// RVA 0x5B00; ?InsertNotificationRecord@NotificationRegistry@@AEAAJPEAUNotificationRecord@1@_NAEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_InsertNotificationRecord(void* self, void* p0, bool p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BF0; ?RegisterOcclusionStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF0U)));
    return target(self, p0, p1);
}

// RVA 0x5CE0; ?InsertSwapChain@CLazyModule@@QEAAJPEAVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLazyModule_InsertSwapChain(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE0U)));
    return target(self, p0);
}

// RVA 0x5DB0; ?BlitOcclusionWarn@CLazyModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CLazyModule_BlitOcclusionWarn(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB0U)));
    target(self, p0);
}

// RVA 0x5DFC; ?Init@OcclusionModuleData@@QEAAXXZ; PDB internal.
inline void OcclusionModuleData_Init(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DFCU)));
    target(self);
}

// RVA 0x6090; ?ClearAllDetours@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearAllDetours(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6090U)));
    return target(self);
}

// RVA 0x65D0; ?UnregisterOcclusionStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D0U)));
    target(self, p0);
}

// RVA 0x6640; ?Unregister@NotificationRegistry@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_Unregister(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6640U)));
    return target(self, p0);
}

// RVA 0x6720; ?Attach@?$CComPtrBase@VCDXGISwapChain@@@ATL@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CComPtrBase_class_CDXGISwapChain__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6720U)));
    target(self, p0);
}

// RVA 0x675C; ?GetSwapChain@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChain(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x675CU)));
    return target(self, p0);
}

// RVA 0x681C; ?AtlComQIPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComQIPtrAssign(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void* (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x681CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A0C; ?ExecuteObjectMain@CAtlComModule@ATL@@QEAAX_N@Z; PDB internal.
inline void CAtlComModule_ExecuteObjectMain(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A0CU)));
    target(self, p0);
}

// RVA 0x7080; ?IsEqualObject@?$CComPtrBase@UIUnknown@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IUnknown__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7080U)));
    return target(self, p0);
}

// RVA 0x7110; ?CreateDXGIFactoryActualImpl2@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl2(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7110U)));
    return target(p0, p1, p2);
}

// RVA 0x7240; ?CreateDXGIFactoryActualImpl@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7240U)));
    return target(p0, p1);
}

// RVA 0x742C; ??$BinaryCompatValue@$0BF@@@YA_NAEAY0BF@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_21(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x742CU)));
    return target(p0, p1, p2);
}

// RVA 0x742C; ??$BinaryCompatValue@$0BK@@@YA_NAEAY0BK@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_26(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x742CU)));
    return target(p0, p1, p2);
}

// RVA 0x742C; ??$BinaryCompatValue@$0BM@@@YA_NAEAY0BM@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_28(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x742CU)));
    return target(p0, p1, p2);
}

// RVA 0x742C; ??$BinaryCompatValue@$0BN@@@YA_NAEAY0BN@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_29(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x742CU)));
    return target(p0, p1, p2);
}

// RVA 0x74FC; ?DoesProcessHaveAnyAdapterBlockList@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_DoesProcessHaveAnyAdapterBlockList() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74FCU)));
    return target();
}

// RVA 0x7524; ??$BinaryCompatValue@$0BE@@@YA_NAEAY0BE@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_20(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7524U)));
    return target(p0, p1, p2);
}

// RVA 0x7524; ??$BinaryCompatValue@$0BG@@@YA_NAEAY0BG@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_22(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7524U)));
    return target(p0, p1, p2);
}

// RVA 0x7544; ??$BinaryCompatValue@$0BP@@@YA_NAEAY0BP@$$CBD_N1@Z; PDB internal.
[[nodiscard]] inline bool global_BinaryCompatValue_31(const void* p0, bool p1, bool p2) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7544U)));
    return target(p0, p1, p2);
}

// RVA 0x791C; ?NotifyAll@NotificationRegistry@@QEBAXXZ; PDB internal.
inline void NotificationRegistry_NotifyAll(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791CU)));
    target(self);
}

// RVA 0x7A04; ?Notify@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_Notify(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A04U)));
    return target(self);
}

// RVA 0x7AB0; ?CreateDXGIFactoryActualImpl1@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryActualImpl1(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB0U)));
    return target(p0, p1);
}

// RVA 0x7B38; ?IsDwmVailSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDwmVailSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B38U)));
    return target(self);
}

// RVA 0x7B80; ?CreateDXGIFactoryImpl@@YAJIPEAPEAUIDXGIFactory1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateDXGIFactoryImpl(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B80U)));
    return target(p0, p1);
}

// RVA 0x7D60; ?IsProcessDWM@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsProcessDWM() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D60U)));
    return target();
}

// RVA 0x7E1C; ?CreateInstance@?$CComObject@VCDXGIFactory@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E1CU)));
    return target(p0);
}

// RVA 0x7EE0; ?Initialize@CDXGIFactory@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_Initialize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE0U)));
    return target(self, p0);
}

// RVA 0x841C; ?Init@CComCriticalSection@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCriticalSection_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x841CU)));
    return target(self);
}

// RVA 0x844C; ?FinalConstruct@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_FinalConstruct(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x844CU)));
    return target(self);
}

// RVA 0x85EC; ?CompatValueImpl@@YAHPEBDPEA_K_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompatValueImpl(const void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(const void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85ECU)));
    return target(p0, p1, p2);
}

// RVA 0x86C0; ?CompatValue@@YAHPEBDPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatValue(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86C0U)));
    return target(p0, p1);
}

// RVA 0x8860; ?CompatString@@YAHPEBDPEA_KPEAD_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_CompatString(const void* p0, void* p1, void* p2, bool p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8860U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8BEC; ?Lock@?$CComCritSecLock@VCComCriticalSection@ATL@@@ATL@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CComCritSecLock_class_ATL__CComCriticalSection__Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8BECU)));
    return target(self);
}

// RVA 0x8CD4; ?IsModernApp@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsModernApp() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CD4U)));
    return target();
}

// RVA 0x8DC0; ?IsHdrEnabled@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsHdrEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DC0U)));
    return target(self);
}

// RVA 0x8E90; ?GetPathId@CDXGIOutput@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetPathId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E90U)));
    return target(self);
}

// RVA 0x9440; ?SampleAdapters@CDXGIFactory@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdapters(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9440U)));
    return target(self);
}

// RVA 0xA420; ?CheckPresentDurationSupport@CDXGISwapChain@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA420U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA750; ?GetAdapterAndSourceInfo@@YAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAdapterAndSourceInfo(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA750U)));
    return target(p0);
}

// RVA 0xA800; ?InternalGetAdapterDesc@CDXGIBaseAdapter@@QEAAAEBUSAdapterDesc@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIBaseAdapter_InternalGetAdapterDesc(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA800U)));
    return target(self);
}

// RVA 0xA830; ??4SAdapterDesc@@QEAAAEAU0@$$QEAU0@@Z; PDB internal.
[[nodiscard]] inline void* SAdapterDesc_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA830U)));
    return target(self, p0);
}

// RVA 0xAE18; ?SampleAdaptersWorker@CDXGIFactory@@AEAAJP6AJPEBU_D3DKMT_CLOSEADAPTER@@@ZP6AJPEBU_D3DKMT_ENUMADAPTERS2@@@ZP6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SampleAdaptersWorker(void* self, const void* p0, const void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE18U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xB584; ?IsAdapterBlocked@CDriverBlockList@@QEAA_NAEBUSAdapterDesc@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterBlocked(void* self, const void* p0, void* p1) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB584U)));
    return target(self, p0, p1);
}

// RVA 0xB6DC; ?IsRemoteDeviceUsingXddmOutputs@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDeviceUsingXddmOutputs() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6DCU)));
    return target();
}

// RVA 0xC160; ?FillInDesc@SAdapterDesc@@AEAAXAEBU_DISPLAYCONFIG_GET_DISPLAY_INFO@@AEBU_D3DKMT_ADAPTERINFO@@P6AJPEBU_D3DKMT_QUERYADAPTERINFO@@@ZP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@Z@Z; PDB internal.
inline void SAdapterDesc_FillInDesc(void* self, const void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC160U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0xC908; ?IsRemoteDevice@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsRemoteDevice() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC908U)));
    return target();
}

// RVA 0xC9A4; ?DXGIThrowFailure@@YAXJ@Z; PDB internal.
inline void global_DXGIThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC9A4U)));
    target(p0);
}

// RVA 0xC9E4; ?EnumAdapterImpl@CDXGIFactory@@QEAAJIPEAPEAUIDXGIAdapter1@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapterImpl(void* self, std::uint32_t p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC9E4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xCC88; ?CreateInstance@?$CComObject@VCDXGIAdapter@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCC88U)));
    return target(p0);
}

// RVA 0xCD10; ?EnumOutputs@CDXGIAdapter@@UEAAJIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD10U)));
    return target(self, p0, p1);
}

// RVA 0xCE68; ?EnumOutputsImpl@CDXGIAdapter@@IEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputsImpl(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCE68U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD298; ?CreateInstance@?$CComObject@VCDXGIOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD298U)));
    return target(p0);
}

// RVA 0xE0C8; ?SetOrdinalAndTakeRef@CDXGIAdapter@@QEAAXIPEAVCDXGIFactory@@PEAUHINSTANCE__@@@Z; PDB internal.
inline void CDXGIAdapter_SetOrdinalAndTakeRef(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE0C8U)));
    target(self, p0, p1, p2);
}

// RVA 0xE4A8; ?TakeRef@CDXGIOutput@@QEAAXAEBUSOutputDesc@@PEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_TakeRef(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE4A8U)));
    target(self, p0, p1);
}

// RVA 0xEAAC; ?LoadThunks@CDXGIBaseAdapter@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_LoadThunks(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEAACU)));
    return target(self);
}

// RVA 0xF964; ?OpenAdapter@CDXGIAdapter@@IEAAXXZ; PDB internal.
inline void CDXGIAdapter_OpenAdapter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xF964U)));
    target(self);
}

// RVA 0x10830; ?GetActivePathAndMode@CDXGIOutput@@QEAAJAEAUDISPLAYCONFIG_PATH_INFO@@AEAUDISPLAYCONFIG_MODE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetActivePathAndMode(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10830U)));
    return target(self, p0, p1);
}

// RVA 0x10B80; ?GetMultiplaneOverlayCaps@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10B80U)));
    return target(self, p0, p1);
}

// RVA 0x10DA0; ?GetContainingOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10DA0U)));
    return target(self, p0);
}

// RVA 0x10FE8; ?GetContainingOutputImpl@CDXGISwapChain@@QEAAJPEAPEAUIDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetContainingOutputImpl(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10FE8U)));
    return target(self, p0, p1);
}

// RVA 0x111D0; ?IsHwndUnderlying@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndUnderlying(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111D0U)));
    return target(self);
}

// RVA 0x111F0; ?GetContainedOutputHwnd@@YAJPEAUHWND__@@AEBV?$CComPtr@VCDXGIFactory@@@ATL@@PEAVCDXGIAdapter@@PEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetContainedOutputHwnd(void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111F0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x11408; ?SetDisplaySurfaceInternal@CDXGIOutput@@QEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurfaceInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11408U)));
    return target(self, p0);
}

// RVA 0x116E0; ?AcquireNextFrame@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_FRAME_INFO@@PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x116E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x11E40; ?ConvertNTStatusToHResult@CDXGIOutputDuplication@@AEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ConvertNTStatusToHResult(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11E40U)));
    return target(self, p0);
}

// RVA 0x11F10; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____bec54200b2aceff7(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11F10U)));
    return target(p0);
}

// RVA 0x11F5C; ?CheckMonitorPowerAndVidPnOwnership@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMonitorPowerAndVidPnOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11F5CU)));
    return target(self);
}

// RVA 0x12060; ?CheckExclusiveOwnership@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckExclusiveOwnership(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12060U)));
    return target(self);
}

// RVA 0x120F0; ?IsRemoteXddmOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsRemoteXddmOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x120F0U)));
    return target(self);
}

// RVA 0x12110; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0MABOAAAM@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____23f350a7f6a67631(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12110U)));
    return target(p0);
}

// RVA 0x12160; ?GetAdapterHandle@CDXGIOutput@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIOutput_GetAdapterHandle(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12160U)));
    return target(self);
}

// RVA 0x12248; ?GetMultiplaneOverlayCapsInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@PEAHPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetMultiplaneOverlayCapsInternal(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12248U)));
    return target(self, p0, p1, p2);
}

// RVA 0x12508; ?DriverSupportsKernelOverlayCaps@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_DriverSupportsKernelOverlayCaps(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12508U)));
    return target(self);
}

// RVA 0x125B4; ?IsMPOAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsMPOAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x125B4U)));
    return target(self);
}

// RVA 0x12660; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAJ@@@V?$Valid@$0IHKAAAF@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAACK@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2147024809__f3d0f0ae2e8998b0(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12660U)));
    return target(p0);
}

// RVA 0x126C0; ?PresentBuffer@CDXGISwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x126C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x13380; ?HRESULTFromNTSTATUS@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HRESULTFromNTSTATUS(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13380U)));
    return target(p0);
}

// RVA 0x13440; ?IsIndirectOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIndirectOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13440U)));
    return target(self);
}

// RVA 0x13460; ?New@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@SAPEAV1@PEAXPEAVCDXGIOutput@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_void__class_CDXGIOutput__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13460U)));
    return target(p0, p1, p2);
}

// RVA 0x134D0; ?ExplicitSynch@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_ExplicitSynch(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x134D0U)));
    target(self, p0);
}

// RVA 0x13780; ?IsFullscreenDDAAllowed@CDXGISwapChain@@IEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenDDAAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13780U)));
    return target(self);
}

// RVA 0x13820; ??$IsFlipModel@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13820U)));
    return target(self);
}

// RVA 0x13890; ?IncrementPresentCount@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_IncrementPresentCount(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13890U)));
    target(self);
}

// RVA 0x13C50; ?PresentImplCore@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@AEAUPresentResultActions@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImplCore(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13C50U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x16C30; ?ValidatePresent@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@PEAUIDXGIResource@@AEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ValidatePresent(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, const void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16C30U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x177B0; ?SetSyncRefreshCountWaitTarget@CDXGIOutput@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x177B0U)));
    return target(self, p0);
}

// RVA 0x17930; ?GetLastPresentCount@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17930U)));
    return target(self, p0);
}

// RVA 0x17BB0; ?FillModeDescFromDesktopWithKernel@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithKernel(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17BB0U)));
    target(self, p0, p1);
}

// RVA 0x17E20; ?IsDesktopAccessible@CDXGIAdapter@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_IsDesktopAccessible(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17E20U)));
    return target(self, p0);
}

// RVA 0x17E90; ?GetFrameStatisticsDWM@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17E90U)));
    return target(self, p0);
}

// RVA 0x183C0; ?GetFrameStatisticsDWM@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x183C0U)));
    return target(self, p0);
}

// RVA 0x18680; ?NTStatusToHResult@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_NTStatusToHResult(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18680U)));
    return target(p0);
}

// RVA 0x18990; ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z; PDB internal.
inline void CModule_RecordJournalImpl(void* self, std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18990U)));
    target(self, p0, p1, p2);
}

// RVA 0x18D70; ?GetBuffer@CDXGISwapChain@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18D70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x19130; ?PresentDWM@CDXGISwapChain@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19130U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x19530; ?Present@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19530U)));
    return target(self, p0, p1);
}

// RVA 0x199D0; ?Present1@?QIDXGISwapChain4@@CDXGISwapChain@@UEAAJIIPEBUDXGI_PRESENT_PARAMETERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGISwapChain4__Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x199D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x19E00; ?PresentImpl@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentImpl(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, const void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19E00U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1ADA0; ?SetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetMetaData(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ADA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1AE1C; ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_HResultFromNT(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AE1CU)));
    return target(p0);
}

// RVA 0x1AE90; ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AE90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1AF60; ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AF60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B02C; ?SetCurrentSwapchainBuffer@CD3D12Device@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetCurrentSwapchainBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B02CU)));
    target(self, p0);
}

// RVA 0x1B100; ?UseProxyFlipCore@CDXGISwapChain@@AEBA_NPEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlipCore(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B100U)));
    return target(self, p0);
}

// RVA 0x1B220; ?IsWaitForQueuedPresentPending@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWaitForQueuedPresentPending(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B220U)));
    return target(self);
}

// RVA 0x1B320; ?RotateBackBufferIdentities@CDXGISwapChain@@QEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_RotateBackBufferIdentities(void* self, const void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B320U)));
    return target(self, p0, p1);
}

// RVA 0x1B680; ?RotateBackBufferIdentities@?$CRotateBackBufferIdentities@UCDXGISwapChainWrapper@@@@QEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRotateBackBufferIdentities_struct_CDXGISwapChainWrapper__RotateBackBufferIdentities(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B680U)));
    return target(self, p0);
}

// RVA 0x1BD30; ?UseProxyFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseProxyFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD30U)));
    return target(self);
}

// RVA 0x1BE64; ?AutomaticUnsychronizedFlips@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_AutomaticUnsychronizedFlips(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE64U)));
    return target(self);
}

// RVA 0x1BF40; ?IsWindowedInternal@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsWindowedInternal(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF40U)));
    return target(self);
}

// RVA 0x1BFE0; ?IsMaximizedWindowedFullscreenEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedFullscreenEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BFE0U)));
    return target(self);
}

// RVA 0x1C080; ?MaximizedWindowedModeFullscreenEnabled@@YA_NAEBUSAdapterDesc@@PEAVCDXGIFactory@@PEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedModeFullscreenEnabled(const void* p0, void* p1, const void* p2) {
    using Fn = bool (*)(const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C080U)));
    return target(p0, p1, p2);
}

// RVA 0x1C33C; ?AcquireNextIndirectBuffer@CDXGISwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireNextIndirectBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C33CU)));
    return target(self);
}

// RVA 0x1C464; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270523____aef8cb7b301dfbda(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C464U)));
    return target(p0);
}

// RVA 0x1C498; ?IsIndirectDisplay@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectDisplay(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C498U)));
    return target(self);
}

// RVA 0x1C4E0; ?InitDirectFlip@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitDirectFlip(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C4E0U)));
    target(self);
}

// RVA 0x1C9A0; ??$IsFlipModel@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFlipModel_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C9A0U)));
    return target(self);
}

// RVA 0x1CE44; ?InitializeSwapChainDeviceState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainDeviceState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE44U)));
    target(self);
}

// RVA 0x1CEF8; ?BindToDwm@CDXGISwapChain@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_BindToDwm(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CEF8U)));
    return target(self);
}

// RVA 0x1D61C; ?RetrieveKMTHandle@@YAIPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_RetrieveKMTHandle(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D61CU)));
    return target(p0);
}

// RVA 0x1D6E8; ?CreateBuffers@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBIPEBQEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_CreateBuffers(void* self, void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D6E8U)));
    target(self, p0, p1, p2);
}

// RVA 0x1E710; ?InitializeSwapChainBuffers@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainBuffers(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E710U)));
    target(self, p0);
}

// RVA 0x1E82C; ?CreateProxiesAndActivateFlip@CDXGISwapChain@@IEAAXPEBI_N1@Z; PDB internal.
inline void CDXGISwapChain_CreateProxiesAndActivateFlip(void* self, const void* p0, bool p1, bool p2) {
    using Fn = void (*)(void*, const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E82CU)));
    target(self, p0, p1, p2);
}

// RVA 0x1EB3C; ?FinalConstruct@CDXGISwapChainApplicationClass@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainApplicationClass_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EB3CU)));
    target(self, p0);
}

// RVA 0x1EBA4; ?InitializeSwapChainWindowState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainWindowState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EBA4U)));
    target(self);
}

// RVA 0x1ED14; ?RegisterSwapChainInGlobalModule@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterSwapChainInGlobalModule(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED14U)));
    target(self);
}

// RVA 0x1ED60; ?InitializeSwapChainCompositionState@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainCompositionState(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ED60U)));
    target(self);
}

// RVA 0x1EDB8; ?InitializeSwapChainState@CDXGISwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGISwapChain_InitializeSwapChainState(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EDB8U)));
    target(self, p0);
}

// RVA 0x1F640; ?GetDesc@CDXGIBaseAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F640U)));
    return target(self, p0);
}

// RVA 0x1F788; ?IsCrossAdapterResourceSupported@CDXGISwapChainWrapper@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChainWrapper_IsCrossAdapterResourceSupported(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F788U)));
    return target(self);
}

// RVA 0x1F7EC; ?InitBuiltInEffects@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBuiltInEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F7ECU)));
    target(self);
}

// RVA 0x1F8B8; ?InitEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F8B8U)));
    target(self);
}

// RVA 0x206D4; ?CreateInstance@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x206D4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x21108; ?ThrowFailure@@YAXJ@Z; PDB internal.
inline void global_ThrowFailure(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21108U)));
    target(p0);
}

// RVA 0x21508; ??4?$CComPtr@UID3D12CommandQueue@@@ATL@@QEAAPEAUID3D12CommandQueue@@AEBV01@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12CommandQueue__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21508U)));
    return target(self, p0);
}

// RVA 0x21660; ?_InternalQueryInterface@CDXGISwapChainApplicationClass@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21660U)));
    return target(self, p0, p1);
}

// RVA 0x22030; ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22030U)));
    target(self);
}

// RVA 0x22030; ?UCEstablishCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22030U)));
    target(self);
}

// RVA 0x221C4; ?ConstructSwapChain@CDXGISwapChainDWMLegacy@@QEAAXAEBUTConstructorArgs@CDXGISwapChain@@@Z; PDB internal.
inline void CDXGISwapChainDWMLegacy_ConstructSwapChain(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x221C4U)));
    target(self, p0);
}

// RVA 0x22240; ?QueryInterface@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22240U)));
    return target(self, p0, p1);
}

// RVA 0x222A4; ?_InternalQueryInterface@CDXGIOutput@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x222A4U)));
    return target(self, p0, p1);
}

// RVA 0x223D0; ?QueryInterface@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x223D0U)));
    return target(self, p0, p1);
}

// RVA 0x223D0; ?QueryInterface@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x223D0U)));
    return target(self, p0, p1);
}

// RVA 0x224F0; ?InlineIsEqualUnknown@ATL@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_InlineIsEqualUnknown(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x224F0U)));
    return target(self, p0);
}

// RVA 0x22520; ?AtlInternalQueryInterface@ATL@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@1@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlInternalQueryInterface(void* self, void* p0, const void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22520U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x229E0; ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FinalConstruct(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x229E0U)));
    target(self, p0);
}

// RVA 0x22C00; ?GetWindowAssociation@CDXGIFactory@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22C00U)));
    return target(self, p0);
}

// RVA 0x22CD0; ?MakeWindowAssociation@CDXGIFactory@@UEAAJPEAUHWND__@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22CD0U)));
    return target(self, p0, p1);
}

// RVA 0x230C8; ?IsMultiSession0@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_IsMultiSession0() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x230C8U)));
    return target();
}

// RVA 0x232B0; ?IsFullscreenStyle@CDXGISwapChain@@IEAA_NJJ@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsFullscreenStyle(void* self, std::int32_t p0, std::int32_t p1) {
    using Fn = bool (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x232B0U)));
    return target(self, p0, p1);
}

// RVA 0x232D4; ?MakeWindowAssociation@CDXGISwapChain@@QEAAXI@Z; PDB internal.
inline void CDXGISwapChain_MakeWindowAssociation(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x232D4U)));
    target(self, p0);
}

// RVA 0x233C0; ?UpdatePrintScreenHandling@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdatePrintScreenHandling(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x233C0U)));
    target(self);
}

// RVA 0x234E0; ?ReleaseOwnershipImpl@CDXGIOutput@@QEAAX_N@Z; PDB internal.
inline void CDXGIOutput_ReleaseOwnershipImpl(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x234E0U)));
    target(self, p0);
}

// RVA 0x2373C; ??4?$CComPtrEx@VCDXGIOutput@@@@QEAAPEAVCDXGIOutput@@PEAV1@@Z; PDB internal.
[[nodiscard]] inline void* CComPtrEx_class_CDXGIOutput__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2373CU)));
    return target(self, p0);
}

// RVA 0x23794; ?FindClosestMatchingModeDwm@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeDwm(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23794U)));
    return target(self, p0, p1, p2);
}

// RVA 0x23858; ?PrepUser@CPrepWin32Sentinel@CDXGISwapChain@@AEAAJAEBUDXGI_OUTPUT_DESC@@PEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPrepWin32Sentinel_PrepUser(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23858U)));
    return target(self, p0, p1);
}

// RVA 0x23A74; ?ApplyHighDPIAwareShim@@YA_NPEAUHMONITOR__@@@Z; PDB internal.
[[nodiscard]] inline bool global_ApplyHighDPIAwareShim(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23A74U)));
    return target(p0);
}

// RVA 0x23BD4; ?ChooseAndAddRefTargetOutput@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEAPEAV2@@Z; PDB internal.
inline void CDXGISwapChain_ChooseAndAddRefTargetOutput(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23BD4U)));
    target(self, p0, p1);
}

// RVA 0x23CC0; ?IsMaximizedWindowedUpgradesEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedUpgradesEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23CC0U)));
    return target(self);
}

// RVA 0x23D20; ?DestroyFocusProxyWindow@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFocusProxyWindow(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23D20U)));
    target(self);
}

// RVA 0x23F44; ?ScenarioEnterOrLeaveFullscreen@CDXGISwapChain@@QEAAJPEAVCDXGIOutput@@_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioEnterOrLeaveFullscreen(void* self, void* p0, bool p1) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23F44U)));
    return target(self, p0, p1);
}

// RVA 0x246F4; ?ScenarioResizeTarget@CDXGISwapChain@@IEAAJPEBUDXGI_MODE_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x246F4U)));
    return target(self, p0);
}

// RVA 0x24CE4; ?ResizeWindow@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@J@Z; PDB internal.
inline void CDXGISwapChain_ResizeWindow(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24CE4U)));
    target(self, p0, p1);
}

// RVA 0x24F6C; ?PrepWin32AndReturnAddRefedOutput@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@PEBUDXGI_MODE_DESC1@@PEAUCDXGIEnumeratedMode@@II_NPEAPEAV3@@Z; PDB internal.
inline void CPrepWin32Sentinel_PrepWin32AndReturnAddRefedOutput(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, std::uint32_t p4, bool p5, void* p6) {
    using Fn = void (*)(void*, void*, const void*, void*, std::uint32_t, std::uint32_t, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24F6CU)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2543C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADEC@@@V?$Valid@$0MABOADDJ@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____43979bc0129c1658(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2543CU)));
    return target(p0);
}

// RVA 0x25498; ?CreateDriverCompatiblePrimary@CDXGISwapChain@@IEAAPEAUIDXGIResource@@PEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@PEBI@Z; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_CreateDriverCompatiblePrimary(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, const void* p6) {
    using Fn = void* (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25498U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x259C0; ??$IsSequential@$0A@@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_0(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x259C0U)));
    return target(self);
}

// RVA 0x259E4; ?CreateAdditionalBackBuffer@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateAdditionalBackBuffer(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x259E4U)));
    target(self, p0);
}

// RVA 0x25B88; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IHKAAAE@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____51483292643d85a4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25B88U)));
    return target(p0);
}

// RVA 0x25D7C; ?CreateFullscreenObjects@CDXGISwapChain@@IEAAXPEAVCDXGIOutput@@PEBUCDXGIEnumeratedMode@@IIPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenObjects(void* self, void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, const void* p4) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25D7CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x26458; ?ReleaseHybridFSSurfaces@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_ReleaseHybridFSSurfaces(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26458U)));
    target(self);
}

// RVA 0x26A44; ?FindClosestMatchingModeImpl@CDXGIOutput@@QEAAJAEBUDXGI_MODE_DESC1@@AEAUCDXGIEnumeratedMode@@PEAUIUnknown@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeImpl(void* self, const void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26A44U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x272F0; ?GetDescImplFromGDI@CDXGIOutput@@AEAAXAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
inline void CDXGIOutput_GetDescImplFromGDI(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x272F0U)));
    target(self, p0, p1);
}

// RVA 0x274B0; ?ApplyCompatResolutionQuirking@@YAXPEAI0@Z; PE export.
inline void global_ApplyCompatResolutionQuirking(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x274B0U)));
    target(p0, p1);
}

// RVA 0x27884; ?FillModeDescFromDesktop@CDXGIOutput@@QEAAXAEAVCDXGIModeDesc@@K@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktop(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27884U)));
    target(self, p0, p1);
}

// RVA 0x27994; ?ValidModeDesc@@YA_NPEAUDXGI_MODE_DESC1@@PEAUIDXGIDeviceInternal3@@PEBDPEAUIDXGIFactory@@@Z; PDB internal.
[[nodiscard]] inline bool global_ValidModeDesc(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = bool (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27994U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x28260; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2005270524____c4dcc31ed7003331(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28260U)));
    return target(p0);
}

// RVA 0x28404; ?IsBlockedOutput@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsBlockedOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28404U)));
    return target(self);
}

// RVA 0x28428; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MABOADAE@@@V?$Valid@$0MABOADDD@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAC@@@V?$Valid@$0MABOADEB@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____7a9e1fbf806af1ac(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28428U)));
    return target(p0);
}

// RVA 0x285B0; ?CheckInterfaceSupport@CDXGIAdapter@@UEAAJAEBU_GUID@@PEAT_LARGE_INTEGER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x285B0U)));
    return target(self, p0, p1);
}

// RVA 0x29848; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29848U)));
    target(p0);
}

// RVA 0x2A330; ?ProcessVideoMemoryReporting@@YAXP6AJPEAU_D3DKMT_QUERYVIDEOMEMORYINFO@@@ZIPEAU_D3DKMT_SEGMENTSIZEINFO@@@Z; PDB internal.
inline void global_ProcessVideoMemoryReporting(void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A330U)));
    target(p0, p1, p2);
}

// RVA 0x2A410; ?QueryInterface@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIAdapter__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A410U)));
    return target(self, p0, p1);
}

// RVA 0x2A6D0; ?ComposePartialPresentation@CDXGISwapChain@@QEAAJAEAU_D3DKMT_DIRTYREGIONS@@KAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ComposePartialPresentation(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, const void* p4, const void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A6D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2B360; ?BltRegion@CDXGISwapChain@@QEAAXPEAUIDXGIResource@@0PEBUSUBRESOURCE_BLT_MAP@@PEAUHRGN__@@PEBUtagPOINT@@@Z; PDB internal.
inline void CDXGISwapChain_BltRegion(void* self, void* p0, void* p1, const void* p2, void* p3, const void* p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B360U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2B5C0; ?Combine@AutoHRGN@@QEAAHPEAUHRGN__@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHRGN_Combine(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B5C0U)));
    return target(self, p0, p1);
}

// RVA 0x2B620; ?Set@AutoHRGN@@QEAAAEAV1@PEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline void* AutoHRGN_Set(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B620U)));
    return target(self, p0);
}

// RVA 0x2B798; ?CreateIndirectSwapChainImpl@CDXGIFactory@@AEAAJPEAUIDXGIDevice@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B798U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2B840; ?PrepareIndirectPresent@CDXGISwapChain@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareIndirectPresent(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B840U)));
    return target(self, p0);
}

// RVA 0x2B9AC; ?SetupIndirectSwapChain@CDXGISwapChain@@AEAAJHPEAVCDXGIOutput@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetupIndirectSwapChain(void* self, std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B9ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x2BD34; ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BD34U)));
    return target(self, p0, p1);
}

// RVA 0x2BEC0; ?DriverSupportsOverlays@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BEC0U)));
    return target(self);
}

// RVA 0x2BF34; ?GetAdapterKernelHandle@CD3D12Device@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetAdapterKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BF34U)));
    return target(self, p0);
}

// RVA 0x2C210; ?GetBaseAdapter@CD3D12Device@@AEAAJAEAV?$CComPtr@UIDXGIAdapter@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetBaseAdapter(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C210U)));
    return target(self, p0);
}

// RVA 0x2C274; ?SetHybridCrossAdapterFlip@CDXGISwapChain@@AEAAJ_NAEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHybridCrossAdapterFlip(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C274U)));
    return target(self, p0, p1);
}

// RVA 0x2C72C; ?AtlComPtrAssign@ATL@@YAPEAUIUnknown@@PEAPEAU2@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* ATL_AtlComPtrAssign(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C72CU)));
    return target(self, p0, p1);
}

// RVA 0x2C790; ?CreateDecodeSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEAUDXGI_DECODE_SWAP_CHAIN_DESC@@PEAUIDXGIResource@@PEAUIDXGIOutput@@PEAPEAUIDXGIDecodeSwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C790U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2C9E0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C9E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2CD0C; ?FindAppRegKey@@YA_NPEBDPEADPEA_KPEA_N0I@Z; PDB internal.
[[nodiscard]] inline bool global_FindAppRegKey(const void* p0, void* p1, void* p2, void* p3, const void* p4, std::uint32_t p5) {
    using Fn = bool (*)(const void*, void*, void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CD0CU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2D7A8; ?CreateSwapChainDWMImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMImpl(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D7A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2D928; ?CreateSwapChainForHwndImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwndImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D928U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2DC00; ?CreateSwapChainForCompositionSurfaceHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DC00U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2DE00; ?CreateSwapChainForHwnd@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUHWND__@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DE00U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x2DFAC; ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionSurfaceHandleEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DFACU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2E100; ?CreateSwapChainForComposition@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E100U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2E2E4; ?ValidateSwapChainSource@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAUSWAP_CHAIN_CREATION_SOURCE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ValidateSwapChainSource(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E2E4U)));
    return target(self, p0, p1);
}

// RVA 0x2E5B0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E5B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2E5CC; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E5CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2E8A0; ?SetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E8A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2E970; ?SetPrivateDataInterface@CDXGISwapChain@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E970U)));
    return target(self, p0, p1);
}

// RVA 0x2E9F8; ?CreateSwapChainImpl@CDXGIFactory@@IEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainImpl(void* self, void* p0, void* p1, bool p2, void* p3, void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, bool, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E9F8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2EDA8; ?CreateSwapChainValidate@CDXGIFactory@@IEAAXPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAVCDXGIOutput@@_NPEAPEAX@Z; PDB internal.
inline void CDXGIFactory_CreateSwapChainValidate(void* self, void* p0, void* p1, void* p2, bool p3, void* p4) {
    using Fn = void (*)(void*, void*, void*, void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EDA8U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2F4B8; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F4B8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2F81C; ?New@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@SAPEAV1@PEAVCDXGISwapChain@@PEAVCDXGIFactory@@P6AX10@Z@Z; PDB internal.
[[nodiscard]] inline void* CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__New(void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F81CU)));
    return target(p0, p1, p2);
}

// RVA 0x2F898; ?InsertSwapChain@CDXGIFactory@@QEAAXPEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_InsertSwapChain(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F898U)));
    target(self, p0);
}

// RVA 0x2FCC0; ?CreateInstance@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXAEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FCC0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2FD44; ?Set@CPrivateData@@IEAAXPEBXII@Z; PDB internal.
inline void CPrivateData_Set(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FD44U)));
    target(self, p0, p1, p2);
}

// RVA 0x2FDD4; ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCompositionEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FDD4U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x307E0; ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForHwndEvent(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x307E0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3097C; ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3097CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x30AE0; ?CreateSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChain_2(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30AE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x30D30; ?CreateInstance@?$CUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30D30U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x30E70; ?CreateInstance@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@SAXAEBUTConstructorArgs@CD3D12Resource@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30E70U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x30F9C; ?_InternalQueryInterface@CD3D12Resource@@QEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource__InternalQueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30F9CU)));
    return target(self, p0, p1);
}

// RVA 0x311B0; ?CreateSwapChainDDA@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x311B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3131C; ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDDAEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3131CU)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x313F0; ?WaitForVBlank@CDXGIOutput@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x313F0U)));
    return target(self);
}

// RVA 0x3153C; ?LogDXGI2FactoryCreateAttempt@CDXGITelemetryHelper@@QEAAXI@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDXGI2FactoryCreateAttempt(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3153CU)));
    target(self, p0);
}

// RVA 0x31750; ?SetMatrixTransform@CDXGISwapChain@@UEAAJPEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31750U)));
    return target(self, p0);
}

// RVA 0x31B40; ?IsYUVSwapChain@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsYUVSwapChain(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31B40U)));
    return target(self);
}

// RVA 0x31B94; ?isfinitematrix@@YA_NAEBUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline bool global_isfinitematrix(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31B94U)));
    return target(p0);
}

// RVA 0x31D80; ?GetMaximumFrameLatency@CDXGISwapChain@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31D80U)));
    return target(self, p0);
}

// RVA 0x32100; ?SetMaximumFrameLatency@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32100U)));
    return target(self, p0);
}

// RVA 0x323A0; ?SetPresentDuration@CDXGISwapChain@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x323A0U)));
    return target(self, p0);
}

// RVA 0x32420; ?SetTargetRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32420U)));
    return target(self, p0);
}

// RVA 0x32560; ?SetSourceRect@CDXGISwapChain@@UEAAJPEBUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32560U)));
    return target(self, p0);
}

// RVA 0x32690; ?IsRectInSize@@YA_NPEBUtagRECT@@II@Z; PDB internal.
[[nodiscard]] inline bool global_IsRectInSize(const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = bool (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32690U)));
    return target(p0, p1, p2);
}

// RVA 0x32700; ?SetDestSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32700U)));
    return target(self, p0, p1);
}

// RVA 0x32820; ?GetDestSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32820U)));
    return target(self, p0, p1);
}

// RVA 0x32950; ?GetTargetRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32950U)));
    return target(self, p0);
}

// RVA 0x32C30; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_NoOp__class_NoOp___bddf6ed4ca9408fd(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32C30U)));
    return target(p0);
}

// RVA 0x32D0C; ?LogSetFullscreenState@CDXGITelemetryHelper@@QEAAXPEBVCDXGISwapChain@@AEBU_LUID@@_NAEBUSetFullscreenStateTelemetryInfo@@AEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetFullscreenState(void* self, const void* p0, const void* p1, bool p2, const void* p3, const void* p4, std::int32_t p5) {
    using Fn = void (*)(void*, const void*, const void*, bool, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32D0CU)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x32E88; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_8f98036642fdab12(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E88U)));
    return target(self);
}

// RVA 0x32EBC; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2005270527___class_Valid_-2005270494__4fd5ef415ea0248c(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32EBCU)));
    return target(p0);
}

// RVA 0x32FA8; ?LogDeviceRemovalSupportStatus@CDXGITelemetryHelper@@QEAAX_NJ@Z; PDB internal.
inline void CDXGITelemetryHelper_LogDeviceRemovalSupportStatus(void* self, bool p0, std::int32_t p1) {
    using Fn = void (*)(void*, bool, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32FA8U)));
    target(self, p0, p1);
}

// RVA 0x33054; ?LogSetMaximumFrameLatency@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@II@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSetMaximumFrameLatency(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33054U)));
    target(self, p0, p1, p2);
}

// RVA 0x33298; ?IsEnabled@?$CTelemetryThrottler@$01@@QEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CTelemetryThrottler_2__IsEnabled(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33298U)));
    return target(self, p0);
}

// RVA 0x33A50; ?Release@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33A50U)));
    return target(self);
}

// RVA 0x33AB0; ?Release@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33AB0U)));
    return target(self);
}

// RVA 0x33C60; ?UCReleaseUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33C60U)));
    return target(self);
}

// RVA 0x33C60; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33C60U)));
    return target(self);
}

// RVA 0x33C90; ?Delete@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33C90U)));
    target(p0);
}

// RVA 0x33C90; ?Delete@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33C90U)));
    target(p0);
}

// RVA 0x33CC0; ?QueryInterface@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33CC0U)));
    return target(self, p0, p1);
}

// RVA 0x33E20; ?Unlock@ObjectLock@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAXXZ; PDB internal.
inline void ObjectLock_Unlock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E20U)));
    target(self);
}

// RVA 0x33E60; ?AddRef@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E60U)));
    return target(self);
}

// RVA 0x33EC0; ?InlineIsEqualGUID@@YAHAEBU_GUID@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InlineIsEqualGUID(const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33EC0U)));
    return target(p0, p1);
}

// RVA 0x33F30; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x340E0; ?ReleaseLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x340E0U)));
    target(self);
}

// RVA 0x34110; ?AcquireBuffer@CDXGISwapChain@@UEAAJPEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34110U)));
    return target(self, p0, p1);
}

// RVA 0x342C0; ?ConvertToKMT@CDXGISwapChain@@SAXPEBUDXGI_MULTIPLANE_OVERLAY_ATTRIBUTES@@PEAU_D3DKMT_MULTIPLANE_OVERLAY_ATTRIBUTES3@@@Z; PDB internal.
inline void CDXGISwapChain_ConvertToKMT(const void* p0, void* p1) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x342C0U)));
    target(p0, p1);
}

// RVA 0x343B0; ?PrepareFlipCustomDuration@CDXGISwapChain@@IEAAXPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IPEAU_D3DKMT_FLIPMODEL_PRESENTHISTORYTOKEN@@@Z; PDB internal.
inline void CDXGISwapChain_PrepareFlipCustomDuration(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x343B0U)));
    target(self, p0, p1, p2);
}

// RVA 0x349A0; ?TakeLock@?$CThreadLock@$0A@@@QEAAXXZ; PDB internal.
inline void CThreadLock_0__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x349A0U)));
    target(self);
}

// RVA 0x34AF0; ?CheckFlipRedirected@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_CheckFlipRedirected(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34AF0U)));
    target(self);
}

// RVA 0x34BA0; ?PresentFullscreenFlip@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@0IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PresentFullscreenFlip(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34BA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x34DE8; ?PrepareWindowedBltCrossAdapterSurface@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_PrepareWindowedBltCrossAdapterSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34DE8U)));
    return target(self);
}

// RVA 0x350C4; ?FlipHybridPrimary@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@IIPEAU_D3DKMT_PRESENT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipHybridPrimary(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x350C4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x35510; ?IsVariableRefreshRateOverrideEligible@CDXGISwapChain@@IEAA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsVariableRefreshRateOverrideEligible(void* self, std::uint32_t p0) {
    using Fn = bool (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35510U)));
    return target(self, p0);
}

// RVA 0x35540; ?IsOutputVariableRefreshRate@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsOutputVariableRefreshRate(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35540U)));
    return target(self);
}

// RVA 0x355F4; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IHKAAAG@@@V?$Valid@$0IHKAAAH@@@V?$Valid@$0IIHKAAAK@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IHKAAAK@@@V?$Valid@$0IHKAACP@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____9fdf827d633f777f(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x355F4U)));
    return target(p0);
}

// RVA 0x356A0; ?AddRef@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356A0U)));
    return target(self);
}

// RVA 0x356E0; ?SetPreviousBackBufferInitialized@CDXGISwapChain@@IEAAXI@Z; PDB internal.
inline void CDXGISwapChain_SetPreviousBackBufferInitialized(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356E0U)));
    target(self, p0);
}

// RVA 0x35780; ?CheckMultiplaneOverlaySupport@CDXGISwapChain@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35780U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x35C50; ?CheckMultiplaneOverlaySupportInternal@CDXGISwapChain@@QEAAJPEAUIDXGIDeviceInternal3@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH22@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckMultiplaneOverlaySupportInternal(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C50U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x36640; ?ShouldActivateGraphicsPerformanceMonitor@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_ShouldActivateGraphicsPerformanceMonitor(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36640U)));
    return target(self);
}

// RVA 0x36680; ?GetBackBufferImplicitRotationCount@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36680U)));
    return target(self);
}

// RVA 0x366F0; ?IsCurrent@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x366F0U)));
    return target(self);
}

// RVA 0x36F30; ?ConvertInvalidPresentCountToZero@CDXGISwapChain@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_ConvertInvalidPresentCountToZero(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36F30U)));
    return target(self, p0);
}

// RVA 0x36F60; ?ApplySwapChainCreationStateFullScreen@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36F60U)));
    return target(self, p0);
}

// RVA 0x36FC8; ?InitializeSwapChainCreationStateFullScreen@CDXGISwapChain@@QEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_InitializeSwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36FC8U)));
    return target(self, p0);
}

// RVA 0x37720; ?GetFullscreenState@CDXGISwapChain@@UEAAJPEAHPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37720U)));
    return target(self, p0, p1);
}

// RVA 0x37930; ?SetFullscreenState@CDXGISwapChain@@UEAAJHPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37930U)));
    return target(self, p0, p1);
}

// RVA 0x38670; ?Release@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38670U)));
    return target(self);
}

// RVA 0x386F0; ?AddRef@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x386F0U)));
    return target(self);
}

// RVA 0x38760; ?GetFrameStatistics@CDXGIOutput@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38760U)));
    return target(self, p0);
}

// RVA 0x388C0; ?GetFrameStatistics@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x388C0U)));
    return target(self, p0);
}

// RVA 0x388F0; ?GetFrameStatisticsMedia@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_MEDIA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x388F0U)));
    return target(self, p0);
}

// RVA 0x38930; ?GetFrameStatisticsImpl@CDXGIOutput@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetFrameStatisticsImpl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38930U)));
    return target(self, p0);
}

// RVA 0x39ACC; ?GetCASOTelemetry@CDXGISwapChain@@QEBAXPEAW4HYBRID_DFLIP_MODE@@PEAHPEAIPEAW4CASO_FALLBACK_REASON@@@Z; PDB internal.
inline void CDXGISwapChain_GetCASOTelemetry(const void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(const void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39ACCU)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x39B80; ?GetAdapterDescByLuid@CDXGIFactory@@QEBAPEBUSAdapterDesc@@AEBU_LUID@@@Z; PDB internal.
[[nodiscard]] inline const void* CDXGIFactory_GetAdapterDescByLuid(const void* self, const void* p0) {
    using Fn = const void* (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39B80U)));
    return target(self, p0);
}

// RVA 0x39C38; ?IsCrossAdapterScanOutEligible@CDXGISwapChain@@QEBA_NPEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCrossAdapterScanOutEligible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C38U)));
    return target(self, p0);
}

// RVA 0x39C70; ?GetLastPresentCount@CDXGISwapChainDWMLegacy@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C70U)));
    return target(self, p0);
}

// RVA 0x3A6B0; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A6B0U)));
    target(p0);
}

// RVA 0x3A6E0; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A6E0U)));
    target(p0);
}

// RVA 0x3A830; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A830U)));
    target(p0, p1, p2);
}

// RVA 0x3AF7C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AF7CU)));
    return target();
}

// RVA 0x3E070; ?GetFrameStatisticsDWM@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS_DWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E070U)));
    return target(self, p0);
}

// RVA 0x3E090; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E090U)));
    target(self);
}

// RVA 0x3E0B0; ?TransitionBackBuffer0ForProtection@CDXGISwapChain@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_TransitionBackBuffer0ForProtection(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E0B0U)));
    return target(self);
}

// RVA 0x3E3D4; ?FinalRelease@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E3D4U)));
    target(self);
}

// RVA 0x3E5A8; ?RemoveObjectFromDebug@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@IEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__RemoveObjectFromDebug(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E5A8U)));
    target(self);
}

// RVA 0x3E66C; ?FinalRelease@CDXGIBaseAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIBaseAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E66CU)));
    target(self);
}

// RVA 0x3E844; ?Destroy@CDestructionNotifier@@QEAAXXZ; PDB internal.
inline void CDestructionNotifier_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E844U)));
    target(self);
}

// RVA 0x3E904; ?RecreateWindowedBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_RecreateWindowedBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E904U)));
    target(self);
}

// RVA 0x3EDAC; ?DestroyPrimarySurface@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyPrimarySurface(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDACU)));
    target(self);
}

// RVA 0x3EDFC; ?DestroyOwnedBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_DestroyOwnedBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDFCU)));
    target(p0);
}

// RVA 0x3EE60; ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z; PDB internal.
inline void CDXGISwapChainWrapper_Blt(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE60U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x3EF8C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAB@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147467263____57990cea927f39d4(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EF8CU)));
    return target(p0);
}

// RVA 0x3EFE0; ?DuplicateOutput@CDXGIOutput@@UEAAJPEAUIUnknown@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EFE0U)));
    return target(self, p0, p1);
}

// RVA 0x3F01C; ?DuplicateOutputInternal@CDXGIOutput@@QEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@_NPEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutputInternal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, bool p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F01CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3F2B8; ?Initialize@CDXGIOutputDuplication@@QEAAJPEAUIUnknown@@PEAVCDXGIBaseAdapter@@PEAVCDXGIOutput@@AEBUDXGI_OUTDUPL_DESC@@IPEBW4DXGI_FORMAT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_Initialize(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, const void* p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F2B8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3F9F0; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____c12d58ec801f6efd(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F9F0U)));
    return target(p0);
}

// RVA 0x3FA20; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAAAKL@@@V?$Valid@$0MAAAAACC@@@V?$Valid@$0MAAAAALL@@@V?$Valid@$0IAAAAACF@@@V?$Valid@$0MAAAAHBI@@@V?$Valid@$0MABOADED@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-1073741811___class_Valid_-1073741130__8dae85e85c45a28e(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA20U)));
    return target(p0);
}

// RVA 0x3FA78; ?CreateInstance@?$CComObject@VCDXGIOutputDuplication@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA78U)));
    return target(p0);
}

// RVA 0x3FC7C; ?FillModeDescFromDesktopWithQDC@CDXGIOutput@@QEAAXAEAUDXGI_MODE_DESC1@@I@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromDesktopWithQDC(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC7CU)));
    target(self, p0, p1);
}

// RVA 0x400CC; ?FillModeDescFromRemoteDesktop@CDXGIOutput@@QEAAXPEAUDXGI_MODE_DESC1@@PEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
inline void CDXGIOutput_FillModeDescFromRemoteDesktop(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x400CCU)));
    target(self, p0, p1);
}

// RVA 0x40190; ?ReleaseLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40190U)));
    target(self);
}

// RVA 0x401AC; ?UseHybridCrossAdapterDirectFlip@CDXGISwapChain@@AEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_UseHybridCrossAdapterDirectFlip(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401ACU)));
    return target(self);
}

// RVA 0x401D4; ??$IsSequential@$00@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsSequential_1(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401D4U)));
    return target(self);
}

// RVA 0x401F8; ?GetOutputWindowForBind@CDXGISwapChain@@QEBAPEAUHWND__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetOutputWindowForBind(const void* self) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401F8U)));
    return target(self);
}

// RVA 0x40230; ?IsHwndBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHwndBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40230U)));
    return target(self);
}

// RVA 0x40260; ?IsWARP@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40260U)));
    return target(self);
}

// RVA 0x40290; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIAdapter@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40290U)));
    target(self);
}

// RVA 0x40290; ?TakeLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40290U)));
    target(self);
}

// RVA 0x402B0; ?PresentDWM@CDXGISwapChainDWMLegacy@@UEAAJIIIPEBUtagRECT@@IPEBUDXGI_SCROLL_RECT@@PEAUIDXGIResource@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x402B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x40330; ?GetDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40330U)));
    return target(self, p0);
}

// RVA 0x42FB0; ?TakeLock@CLockedFactoryChild@@UEAAXXZ; PDB internal.
inline void CLockedFactoryChild_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42FB0U)));
    target(self);
}

// RVA 0x43084; ?RemoveFactory@CModule@@QEAAXPEAVCDXGIFactory@@AEA_N@Z; PDB internal.
inline void CModule_RemoveFactory(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43084U)));
    target(self, p0, p1);
}

// RVA 0x4338C; ?CheckPowerState@CDXGIOutput@@QEAAJPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckPowerState(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4338CU)));
    return target(self, p0);
}

// RVA 0x43490; ?GetBackBufferImplicitRotationCount@CDXGISwapChainDWMLegacy@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetBackBufferImplicitRotationCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43490U)));
    return target(self);
}

// RVA 0x43720; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43720U)));
    return target(self, p0);
}

// RVA 0x441B0; ?SynchronizeCurrentDisplayProperties@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_SynchronizeCurrentDisplayProperties(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x441B0U)));
    target(self);
}

// RVA 0x44400; ?GetCurrentResourceAndCommandQueue@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44400U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44654; ?FinalRelease@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44654U)));
    target(self);
}

// RVA 0x447C0; ?QueryInterface@?$CComObject@VCDXGIFactory@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x447C0U)));
    return target(self, p0, p1);
}

// RVA 0x48B4C; ?ProxyFlipBufferIndex@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyFlipBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B4CU)));
    return target(self);
}

// RVA 0x48BB8; ?IsWindowTransparent@@YAHPEAUHWND__@@PEAUtagWINDOWINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowTransparent(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48BB8U)));
    return target(p0, p1);
}

// RVA 0x48CB0; ?IsWindowCloaked@@YAHPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsWindowCloaked(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48CB0U)));
    return target(p0);
}

// RVA 0x48D14; ?ProxyBuffer@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ProxyBuffer(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48D14U)));
    return target(self);
}

// RVA 0x48DA0; ?GetDesc1@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48DA0U)));
    return target(self, p0);
}

// RVA 0x48E10; ?GetDescImpl@CDXGIOutput@@AEAAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDescImpl(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48E10U)));
    return target(self, p0, p1);
}

// RVA 0x48F70; ?GetCurrentBackBufferIndex@CDXGISwapChain@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48F70U)));
    return target(self);
}

// RVA 0x48FE4; ?IsMaximizedWindowedSwapEffectTransitionEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsMaximizedWindowedSwapEffectTransitionEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48FE4U)));
    return target(self);
}

// RVA 0x49020; ?MaximizedWindowedSwapEffectTransitionEnabled@@YA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_MaximizedWindowedSwapEffectTransitionEnabled(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49020U)));
    return target(p0);
}

// RVA 0x49050; ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@@Z; PDB internal.
[[nodiscard]] inline bool CModule_MaximizedWindowedSwapEffectTransition(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49050U)));
    return target(self, p0);
}

// RVA 0x4907C; ?TransformDirtyRegions@CDXGISwapChain@@QEAAXAEAU_D3DKMT_DIRTYREGIONS@@PEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_TransformDirtyRegions(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4907CU)));
    target(self, p0, p1);
}

// RVA 0x491E0; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x491E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x49334; ?Retrieve@CPrivateData@@QEBAXPEAX@Z; PDB internal.
inline void CPrivateData_Retrieve(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49334U)));
    target(self, p0);
}

// RVA 0x49390; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49390U)));
    return target();
}

// RVA 0x493A0; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAACH@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_7ec2360c680c72fd(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x493A0U)));
    return target(self);
}

// RVA 0x493F0; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x493F0U)));
    return target();
}

// RVA 0x49400; ?SetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49400U)));
    target(self, p0);
}

// RVA 0x49470; ?InsertImplicitSync@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49470U)));
    return target(self);
}

// RVA 0x49618; ?GetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49618U)));
    return target(self, p0, p1, p2);
}

// RVA 0x497BC; ?RemoveOutput@CDXGIAdapter@@QEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CDXGIAdapter_RemoveOutput(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x497BCU)));
    target(self, p0);
}

// RVA 0x498A0; ?CloserDMF@?$CCloserDMF@$01@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_2__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x498A0U)));
    return target(self, p0, p1);
}

// RVA 0x49940; ?GetAdapterCapabilities@CDXGIBaseAdapter@@UEAAXPEAUDXGI_ADAPTER_CAPABILITIES@@@Z; PDB internal.
inline void CDXGIBaseAdapter_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49940U)));
    target(self, p0);
}

// RVA 0x499B0; ?Release@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x499B0U)));
    return target(self);
}

// RVA 0x49A30; ?GetFrameLatencyWaitableObject@CDXGISwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49A30U)));
    return target(self);
}

// RVA 0x49C10; ?_GetEntries@CDXGISwapChain@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGISwapChain__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49C10U)));
    return target();
}

// RVA 0x49C20; ?Release@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49C20U)));
    return target(self);
}

// RVA 0x49E18; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MABOAAAG@@@V?$Valid@$0MABOAAAF@@@V?$Valid@$0IABOAAAA@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____1533040e122aba39(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E18U)));
    return target(p0);
}

// RVA 0x49E70; ?ReleaseLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E70U)));
    target(self);
}

// RVA 0x49E88; ?GetFullscreenStateNonInvasive@CDXGISwapChain@@QEAAXPEAH@Z; PDB internal.
inline void CDXGISwapChain_GetFullscreenStateNonInvasive(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E88U)));
    target(self, p0);
}

// RVA 0x49EC0; ?UCAddUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49EC0U)));
    return target(self);
}

// RVA 0x49FA0; ?UCReleaseUse@CPublicUseCountWatcher@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49FA0U)));
    return target(self);
}

// RVA 0x49FC4; ?NumOutputs@CDXGIAdapter@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIAdapter_NumOutputs(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49FC4U)));
    return target(self, p0);
}

// RVA 0x4A07C; ?ETWWrite@CDXGIAdapter@@QEAAXXZ; PDB internal.
inline void CDXGIAdapter_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A07CU)));
    target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGIAdapter@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIAdapter__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGIFactory@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGIOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9D0; ?AddRef@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9D0U)));
    return target(self);
}

// RVA 0x4A9E4; ?IsDWMPlane@CDXGISwapChain@@AEBA_NI@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsDWMPlane(const void* self, std::uint32_t p0) {
    using Fn = bool (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A9E4U)));
    return target(self, p0);
}

// RVA 0x4AA10; ?TakeLock@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA10U)));
    target(self);
}

// RVA 0x4AA28; ??4?$CComPtr@UID3D12Fence@@@ATL@@QEAAPEAUID3D12Fence@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CComPtr_struct_ID3D12Fence__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA28U)));
    return target(self, p0);
}

// RVA 0x4AB50; ?EnumAdapters@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB50U)));
    return target(self, p0, p1);
}

// RVA 0x4AD40; ?ApplicationPresentationMode@CDXGIFactory@@UEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AD40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4AE10; ?ApplicationPresentationModeImpl@CDXGIFactory@@QEAAJPEAUHWND__@@PEAXPEAW4DXGI_APPLICATION_PRESENT_MODE@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_ApplicationPresentationModeImpl(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AE10U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4B528; ?IsDriverUpdateInProgress@CDXGIBaseAdapter@@QEAAJAEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_IsDriverUpdateInProgress(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B528U)));
    return target(self, p0);
}

// RVA 0x4B5B0; ?RecordHRESULTAlwaysLongWideMessage@@YAJJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULTAlwaysLongWideMessage(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B5B0U)));
    return target(p0, p1);
}

// RVA 0x4B6E0; ?RecordHRESULTAlways@@YAXJPEBD0H@Z; PDB internal.
inline void global_RecordHRESULTAlways(std::int32_t p0, const void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(std::int32_t, const void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B6E0U)));
    target(p0, p1, p2, p3);
}

// RVA 0x4B6E0; ?RecordJournal@@YAXIPEBD_N@Z; PDB internal.
inline void global_RecordJournal(std::uint32_t p0, const void* p1, bool p2) {
    using Fn = void (*)(std::uint32_t, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B6E0U)));
    target(p0, p1, p2);
}

// RVA 0x4B6F0; ?IsSoftware@SAdapterDesc@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool SAdapterDesc_IsSoftware(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B6F0U)));
    return target(self);
}

// RVA 0x4B720; ?IsLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B720U)));
    return target(self);
}

// RVA 0x4B760; ?GetCurrentCommandQueue@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B760U)));
    return target(self, p0, p1);
}

// RVA 0x4B7F0; ?GetLogicalSurfaceHandle@CDXGISwapChain@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7F0U)));
    return target(self, p0);
}

// RVA 0x4B898; ?IsCompositionBinding@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsCompositionBinding(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B898U)));
    return target(self);
}

// RVA 0x4B8D0; ?ReparentOutputs@@YAXPEAUSAdapterDesc@@0@Z; PDB internal.
inline void global_ReparentOutputs(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B8D0U)));
    target(p0, p1);
}

// RVA 0x4BD50; ?ReleaseLock@?$CLockedIndirectFactoryChild@VCDXGIOutput@@@@UEAAXXZ; PDB internal.
inline void CLockedIndirectFactoryChild_class_CDXGIOutput__ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BD50U)));
    target(self);
}

// RVA 0x4BD70; ?GetParent@CDXGIBaseAdapter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIBaseAdapter_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BD70U)));
    return target(self, p0, p1);
}

// RVA 0x4BE00; ?Lock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE00U)));
    return target(self);
}

// RVA 0x4BE20; ?CheckMultiplaneOverlaySupport@CDXGISwapChainDWMLegacy@@UEAAJIPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4C01C; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@V3@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_fc736d87955f122b(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C01CU)));
    return target(self);
}

// RVA 0x4C050; ?RecordHRESULT@@YAJJPEBD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RecordHRESULT(std::int32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C050U)));
    return target(p0, p1);
}

// RVA 0x4C0E0; ?Convert@CHDRConverterDx11@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C0E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4C3C0; ?Render@CRenderPassQuad@RenderPassDx11@@QEAAJPEAUID3D11DeviceContext1@@PEAUID3D11Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C3C0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4CDAC; ?SetupRenderState@CRenderPassQuad@RenderPassDx11@@AEAAJPEAUID3D11DeviceContext1@@IIPEAPEAUID3DDeviceContextState@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_SetupRenderState(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CDACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D0D0; ?ClearAdapters@CDXGIFactory@@AEAAXP6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_ClearAdapters(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0D0U)));
    target(self, p0);
}

// RVA 0x4D298; ?FinalRelease@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D298U)));
    target(self);
}

// RVA 0x4D5C0; ?Unlock@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D5C0U)));
    return target(self);
}

// RVA 0x4D610; ?AcquireResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D610U)));
    target(self, p0);
}

// RVA 0x4D640; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D640U)));
    return target();
}

// RVA 0x4D640; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D640U)));
    return target();
}

// RVA 0x4D640; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D640U)));
    return target();
}

// RVA 0x4D640; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D640U)));
    return target();
}

// RVA 0x4D640; ?_GetEntries@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D640U)));
    return target();
}

// RVA 0x4D774; ?attach@UniqueHMODULE@@QEAAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void UniqueHMODULE_attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D774U)));
    target(self, p0);
}

// RVA 0x4D9A0; ?Release@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D9A0U)));
    return target(self);
}

// RVA 0x4DA90; ?UCAddUse@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA90U)));
    return target(self);
}

// RVA 0x4DA90; ?UCAddUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA90U)));
    return target(self);
}

// RVA 0x4DA90; ?UCAddUse@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA90U)));
    return target(self);
}

// RVA 0x4DE48; ?IsNonSequenceConsumer@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_IsNonSequenceConsumer(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE48U)));
    return target(self);
}

// RVA 0x4DFF0; ?GetFramePointerShape@CDXGIOutputDuplication@@UEAAJIPEAXPEAIPEAUDXGI_OUTDUPL_POINTER_SHAPE_INFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E1C0; ?GetFrameMoveRects@CDXGIOutputDuplication@@UEAAJIPEAUDXGI_OUTDUPL_MOVE_RECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E1C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E210; ?GetFrameDirtyRects@CDXGIOutputDuplication@@UEAAJIPEAUtagRECT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E210U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E39C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@V9@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____ddb42e2198b37b45(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E39CU)));
    return target(p0);
}

// RVA 0x4E3F8; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAD@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_6ea7817d8b94e45e(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3F8U)));
    return target(self);
}

// RVA 0x4E448; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAAABH@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAACD@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____40043acae454ffa0(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E448U)));
    return target(p0);
}

// RVA 0x4E4A0; ?CheckDirectFlipSupport@CDXGISwapChain@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E4A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E670; ?EnumOutputs2@CDXGIAdapter@@UEAAJIIPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E670U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E898; ?PrepareInfoForTelemetry@EnumAdapterByGpuPreferenceInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t EnumAdapterByGpuPreferenceInfo_PrepareInfoForTelemetry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E898U)));
    return target(self);
}

// RVA 0x4EA68; ?SetDWORDWatch@CRegistryWatcher@@QEAAJPEAUHKEY__@@PEBD1_NP6AX2KPEAX@Z3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRegistryWatcher_SetDWORDWatch(void* self, void* p0, const void* p1, const void* p2, bool p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, bool, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA68U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4EB48; ?Cleanup@CRegistryWatcher@@AEAAXXZ; PDB internal.
inline void CRegistryWatcher_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB48U)));
    target(self);
}

// RVA 0x4EBC4; ?MarkPresent@CD3D12Device@@QEAAXPEBUDXGI_PRESENTSURFACE@@IPEBU_D3DKMT_PRESENT@@@Z; PDB internal.
inline void CD3D12Device_MarkPresent(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EBC4U)));
    target(self, p0, p1, p2);
}

// RVA 0x4EC40; ?CloserDMF@?$CCloserDMF@$02@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_3__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC40U)));
    return target(self, p0, p1);
}

// RVA 0x4ECD4; ?CleanupThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAXXZ; PDB internal.
inline void ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__CleanupThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ECD4U)));
    target(self);
}

// RVA 0x4EEA0; ?CheckPresentDurationSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F330; ?GetResourceParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F330U)));
    return target(self, p0, p1);
}

// RVA 0x4F370; ?GetDesc1@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F370U)));
    return target(self, p0);
}

// RVA 0x4F4C0; ?AtlWinModuleTerm@ATL@@YAJPEAU_ATL_WIN_MODULE70@1@PEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ATL_AtlWinModuleTerm(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F4C0U)));
    return target(self, p0, p1);
}

// RVA 0x4F588; ?RemoveAll@?$CSimpleArray@GV?$CSimpleArrayEqualHelper@G@ATL@@@ATL@@QEAAXXZ; PDB internal.
inline void CSimpleArray_unsigned_short__class_ATL__CSimpleArrayEqualHelper_unsigned_short____RemoveAll(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F588U)));
    target(self);
}

// RVA 0x4FB50; ??$EqualDMF@$01@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_2(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FB50U)));
    return target(p0, p1);
}

// RVA 0x4FBA0; ?WaitForVBlankOrObjects@CDXGIOutput@@UEAAJIPEBQEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FBA0U)));
    return target(self, p0, p1);
}

// RVA 0x4FC90; ?CheckHardwareCompositionSupport@CDXGIOutput@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_CheckHardwareCompositionSupport(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FC90U)));
    return target(self, p0);
}

// RVA 0x4FDDC; ?AdjustPresentLimitSemaphore@CD3D12Device@@AEAAXI@Z; PDB internal.
inline void CD3D12Device_AdjustPresentLimitSemaphore(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDDCU)));
    target(self, p0);
}

// RVA 0x4FE70; ?GetFlipExSemaphoreHandle@CD3D12Device@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CD3D12Device_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE70U)));
    return target(self);
}

// RVA 0x4FF50; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF50U)));
    return target();
}

// RVA 0x500C0; ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x500C0U)));
    return target(self, p0, p1);
}

// RVA 0x508D0; ?Convert@CHDRConverterDx12@@UEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_Convert(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x508D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x50B18; ?Render@CRenderPassQuad@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@PEAUID3D12Resource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_Render_2(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50B18U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x51044; ?EnsureRenderResourceForNode@CRenderPassQuad@RenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51044U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51190; ?WaitForFence@WaitableFence@RenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitForFence(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51190U)));
    return target(self);
}

// RVA 0x51218; ?SignalFence@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51218U)));
    return target(self, p0);
}

// RVA 0x51274; ?DetermineNodeIndexFromCommandQueue@@YAIPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DetermineNodeIndexFromCommandQueue(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51274U)));
    return target(p0, p1);
}

// RVA 0x512EC; ?EnsureShaderResourceForNode@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_EnsureShaderResourceForNode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x512ECU)));
    return target(self, p0);
}

// RVA 0x51AAC; ?FinalRelease@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51AACU)));
    target(self);
}

// RVA 0x52210; ?Release@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52210U)));
    return target(self);
}

// RVA 0x52280; ?CreateSoftwareAdapter@CDXGIFactory@@UEAAJPEAUHINSTANCE__@@PEAPEAUIDXGIAdapter@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52280U)));
    return target(self, p0, p1);
}

// RVA 0x525D0; ?IsWARPOrRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsWARPOrRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525D0U)));
    return target(p0);
}

// RVA 0x52654; ?IsRef@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsRef(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52654U)));
    return target(p0);
}

// RVA 0x526D0; ?GetDDIHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x526D0U)));
    return target(self, p0);
}

// RVA 0x52710; ?GetHMonitor@CDXGIOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52710U)));
    return target(self);
}

// RVA 0x52850; ?Release@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52850U)));
    return target(self);
}

// RVA 0x52868; ?RestoreOriginalMode@CModule@@QEAAXXZ; PDB internal.
inline void CModule_RestoreOriginalMode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52868U)));
    target(self);
}

// RVA 0x52920; ?SwapChainDeath@CDXGIFactory@@SAXPEAV1@PEAVCDXGISwapChain@@@Z; PDB internal.
inline void CDXGIFactory_SwapChainDeath(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52920U)));
    target(p0, p1);
}

// RVA 0x52A98; ?SetHudSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetHudSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52A98U)));
    target(self, p0);
}

// RVA 0x52B30; ?CloserDMF@?$CCloserDMF@$0A@@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_0__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B30U)));
    return target(self, p0, p1);
}

// RVA 0x52B50; ?Release@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B50U)));
    return target(self);
}

// RVA 0x52DA0; ?CheckDirectFlipSupport@CDXGISwapChainDWMLegacy@@UEAAJIPEAUIDXGIResource@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52DA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52E00; ?AddRef@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E00U)));
    return target(self);
}

// RVA 0x52E60; ?GetDevice@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52E60U)));
    return target(self, p0, p1);
}

// RVA 0x52FF0; ?LOEnter@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FF0U)));
    target(self);
}

// RVA 0x53008; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0MAAAAAAN@@@V?$Valid@$0MAAAACLG@@@V?$Valid@$0MAAAACCF@@@V?$Valid@$0MAAAAAAB@@@V?$Valid@$0MAAAAALL@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-1073741811____e1c6cdd49e85e292(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53008U)));
    return target(p0);
}

// RVA 0x53080; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53080U)));
    return target();
}

// RVA 0x53080; ?_GetEntries@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGISwapChain4@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGISwapChain4___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53080U)));
    return target();
}

// RVA 0x53090; ?QueryInterfaceTest@@YA_NPEAUIUnknown@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline bool global_QueryInterfaceTest(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53090U)));
    return target(p0, p1);
}

// RVA 0x530E0; ?AddRef@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530E0U)));
    return target(self);
}

// RVA 0x53120; ??$EqualDMF@$0A@@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_0(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53120U)));
    return target(p0, p1);
}

// RVA 0x53134; ?DestroyFullscreenProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyFullscreenProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53134U)));
    target(self);
}

// RVA 0x53220; ?LOLeave@CLockOwner@@UEAAXXZ; PDB internal.
inline void CLockOwner_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53220U)));
    target(self);
}

// RVA 0x53310; ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGILightweightDevice_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53310U)));
    return target(self);
}

// RVA 0x5334C; ?IsHDREnabled@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsHDREnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5334CU)));
    return target(self);
}

// RVA 0x533A0; ?Execute@CHDRConverter@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x533A0U)));
    return target(self, p0);
}

// RVA 0x53470; ?ExecuteInternal@CHDRConverter@@AEAAJPEAUIUnknown@@PEAUIDXGIResource@@II1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_ExecuteInternal(void* self, void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53470U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x534F8; ?QueryDxgGameConfigStoreGPropHonorFSEWinCompat@@YA_NPEAUIGameConfigStore@ExecutionModel@@_N@Z; PDB internal.
[[nodiscard]] inline bool global_QueryDxgGameConfigStoreGPropHonorFSEWinCompat(void* p0, bool p1) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x534F8U)));
    return target(p0, p1);
}

// RVA 0x53630; ?CheckDwmVidPnOwnership@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53630U)));
    return target(self, p0);
}

// RVA 0x53740; ?EnumAdapters1@CDXGIFactory@@UEAAJIPEAPEAUIDXGIAdapter1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53740U)));
    return target(self, p0, p1);
}

// RVA 0x53C50; ?GetPrimaryVidPnSourceId@CDXGIBaseAdapter@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIBaseAdapter_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C50U)));
    return target(self);
}

// RVA 0x53CD0; ?GetDeviceRemovedReason@CD3D12Device@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53CD0U)));
    return target(self);
}

// RVA 0x53EA0; ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@UEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53EA0U)));
    return target(self, p0);
}

// RVA 0x53ED8; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270490___cla_0e0fdaddf8857b5d(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53ED8U)));
    return target(self);
}

// RVA 0x53F14; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_2fb030a0edf33b70(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F14U)));
    return target(self);
}

// RVA 0x53F48; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IIHKAACF@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024809___class_Valid_-2147024882__781f32c94730e2ae(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F48U)));
    return target(p0);
}

// RVA 0x53FB0; ??$EqualDMF@$02@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_3(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53FB0U)));
    return target(p0, p1);
}

// RVA 0x53FD0; ?GetGammaControlCapabilities@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53FD0U)));
    return target(self, p0);
}

// RVA 0x542E0; ?OpenKernelHandle@CDXGIAdapter@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542E0U)));
    return target(self, p0);
}

// RVA 0x54390; ??_FAutoHRGN@@QEAAXXZ; PDB internal.
inline void AutoHRGN__default_constructor_closure(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54390U)));
    target(self);
}

// RVA 0x5454C; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAADG@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024882____cb652424fed95427(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5454CU)));
    return target(p0);
}

// RVA 0x5472C; ?WindowedSwapEffectUpgradePerAppDisabled@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_WindowedSwapEffectUpgradePerAppDisabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5472CU)));
    return target(self);
}

// RVA 0x548E0; ?CloseKernelHandle@CDXGIAdapter@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548E0U)));
    return target(self, p0);
}

// RVA 0x5492C; ?HasAnyHdrOutput@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_HasAnyHdrOutput(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5492CU)));
    return target(self);
}

// RVA 0x549F0; ?Release@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x549F0U)));
    return target(self);
}

// RVA 0x549F0; ?Release@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x549F0U)));
    return target(self);
}

// RVA 0x54A50; ?GetMultiplaneOverlayCaps@CDXGISwapChain@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54A50U)));
    return target(self, p0);
}

// RVA 0x54AE0; ?CloserDMF@?$CCloserDMF@$00@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_1__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54AE0U)));
    return target(self, p0, p1);
}

// RVA 0x54BB0; ?EscapeCB@@YAJPEAXPEBU_D3DDDICB_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EscapeCB(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54BB0U)));
    return target(p0, p1);
}

// RVA 0x54C30; ?CreateCompositionSurface@CDXGISwapChain@@IEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54C30U)));
    return target(self, p0);
}

// RVA 0x54E10; ??$EqualDMF@$00@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_1(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E10U)));
    return target(p0, p1);
}

// RVA 0x56968; ??$StretchScanline@$0BM@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56968; ??$StretchScanline@$0BM@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56968; ??$StretchScanline@$0BM@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56968; ??$StretchScanline@$0BN@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56968; ??$StretchScanline@$0BN@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56968; ??$StretchScanline@$0BN@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56968U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x56A80; ?IsIndependentFlipSupported@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A80U)));
    return target(self);
}

// RVA 0x56B08; ?IsIFlipAllowed@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsIFlipAllowed(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B08U)));
    return target(self);
}

// RVA 0x57098; ?Validate@?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IAAAEAAF@@@V?$Valid@$0IIHKAACF@@@V?$Valid@$0IIHGAIHK@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAAAC@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAAAD@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@SA_NI@Z; PDB internal.
[[nodiscard]] inline bool DXGIContract_class_Valid_0___class_Valid_-2147024882___class_Valid_-2005270523__d886f00ca470931a(std::uint32_t p0) {
    using Fn = bool (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57098U)));
    return target(p0);
}

// RVA 0x57118; ?CreatePresentLimitSemaphore@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreatePresentLimitSemaphore(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57118U)));
    return target(p0);
}

// RVA 0x573F0; ?Release@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIOutputDuplication__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x573F0U)));
    return target(self);
}

// RVA 0x57470; ?SetBackgroundColor@CDXGISwapChain@@UEAAJPEBU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57470U)));
    return target(self, p0);
}

// RVA 0x57630; ?GetFullscreenDesc@CDXGISwapChain@@UEAAJPEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57630U)));
    return target(self, p0);
}

// RVA 0x577D0; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x577D0U)));
    target(p0);
}

// RVA 0x577F0; ?GetDesc@CDXGIOutput@@UEAAJPEAUDXGI_OUTPUT_DWM_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x577F0U)));
    return target(self, p0);
}

// RVA 0x57840; ?DuplicateHandleSameAccess@@YAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DuplicateHandleSameAccess(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57840U)));
    return target(p0, p1);
}

// RVA 0x578F0; ?QueryInterface@?$CComObject@VCDXGIOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x578F0U)));
    return target(self, p0, p1);
}

// RVA 0x578FC; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IHKAAAB@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHKAAAL@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_142213121___class_0b8b0a5de3dac1c9(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x578FCU)));
    return target(self);
}

// RVA 0x57950; ?RetireUsage@CDXGIBaseAdapter@@UEAAXI@Z; PDB internal.
inline void CDXGIBaseAdapter_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57950U)));
    target(self, p0);
}

// RVA 0x57A14; ?FindBasicRender@CDXGIFactory@@AEAAXAEAI@Z; PDB internal.
inline void CDXGIFactory_FindBasicRender(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A14U)));
    target(self, p0);
}

// RVA 0x58510; ?UnRegister@CTelemetryHelper@@UEAAXXZ; PDB internal.
inline void CTelemetryHelper_UnRegister(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58510U)));
    target(self);
}

// RVA 0x58830; ?CreateInstance@?$CComCreator@V?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@@ATL@@SAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComCreator_class_ATL__CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy____CreateInstance(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58830U)));
    return target(p0, p1, p2);
}

// RVA 0x58990; ?ReleaseOwnership@CDXGIOutput@@UEAAXXZ; PDB internal.
inline void CDXGIOutput_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58990U)));
    target(self);
}

// RVA 0x589DC; ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogResizeBuffersFullscreenProxyModeEvent(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x589DCU)));
    target(self, p0, p1);
}

// RVA 0x58A70; ?ForgetThisPrimary@CDXGIOutput@@SAXPEAV1@PEAX@Z; PDB internal.
inline void CDXGIOutput_ForgetThisPrimary(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58A70U)));
    target(p0, p1);
}

// RVA 0x58B90; ?GetBuffer@CDXGISwapChainDWMLegacy@@UEAAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58B90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58CFC; ?GetConfigValueFromBuffer@@YAIPEBXK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_GetConfigValueFromBuffer(const void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58CFCU)));
    return target(p0, p1);
}

// RVA 0x58D30; ?Release@?$CComPtrBase@UID3D12Device@@@ATL@@QEAAXXZ; PDB internal.
inline void CComPtrBase_struct_ID3D12Device__Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D30U)));
    target(self);
}

// RVA 0x58D60; ?ScenarioResizeBuffers@CDXGISwapChain@@IEAAJIPEBIPEBQEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ScenarioResizeBuffers(void* self, std::uint32_t p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58F34; ?UnbindFromDwm@CDXGISwapChain@@QEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_UnbindFromDwm(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58F34U)));
    target(self, p0);
}

// RVA 0x59110; ?DestroyBackBuffers@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_DestroyBackBuffers(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59110U)));
    target(self);
}

// RVA 0x592D0; ?AddRef@CLockOwner@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CLockOwner_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x592D0U)));
    return target(self);
}

// RVA 0x592D0; ?AddRef@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x592D0U)));
    return target(self);
}

// RVA 0x592D0; ?AddRef@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x592D0U)));
    return target(self);
}

// RVA 0x593E0; ?OpenSharedResource1@CD3D12Device@@UEAAJPEAXAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x593E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x59484; ?ReturnCreatedResource@CD3D12Device@@AEAAJJPEAUIUnknown@@PEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedResource(void* self, std::int32_t p0, void* p1, void* p2, void* p3, bool p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59484U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x595D4; ?IsRedirected@CDXGISwapChain@@IEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsRedirected(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x595D4U)));
    return target(self);
}

// RVA 0x596C0; ?FindClosestMatchingMode@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x596C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x598F8; ?IsWindowedSwapEffectUpgradeRequired@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsWindowedSwapEffectUpgradeRequired(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x598F8U)));
    return target(self);
}

// RVA 0x59A00; ?AddRef@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59A00U)));
    return target(self);
}

// RVA 0x59A90; ?_GetEntries@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59A90U)));
    return target();
}

// RVA 0x59BA8; ?SetStretchSupported@CDXGIOutput@@QEBAX_N@Z; PDB internal.
inline void CDXGIOutput_SetStretchSupported(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59BA8U)));
    target(self, p0);
}

// RVA 0x59C2C; ?IdempotentInitialze@GPMHelper@@QEAAXXZ; PDB internal.
inline void GPMHelper_IdempotentInitialze(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59C2CU)));
    target(self);
}

// RVA 0x59CA0; ?GetMultiplaneOverlayCaps@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59CA0U)));
    return target(self, p0);
}

// RVA 0x59CC0; ?Release@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59CC0U)));
    return target(self);
}

// RVA 0x59D30; ?GetDesc@CDXGIOutputDuplication@@UEAAXPEAUDXGI_OUTDUPL_DESC@@@Z; PDB internal.
inline void CDXGIOutputDuplication_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D30U)));
    target(self, p0);
}

// RVA 0x59D60; ?_GetEntries@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D60U)));
    return target();
}

// RVA 0x59D70; ?AddRef@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D70U)));
    return target(self);
}

// RVA 0x59D70; ?AddRef@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D70U)));
    return target(self);
}

// RVA 0x59F50; ?Release@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59F50U)));
    return target(self);
}

// RVA 0x5A0F8; ?Delete@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXPEAV1@@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A0F8U)));
    target(p0);
}

// RVA 0x5A258; ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_InitThunks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A258U)));
    return target(self);
}

// RVA 0x5A4A0; ?CheckDwmVidPnOwnership@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A4A0U)));
    return target(self, p0);
}

// RVA 0x5A624; ?IsAdapterDriverVersionBlocked@CDriverBlockList@@AEBA_NAEBUSAdapterDesc@@PEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_IsAdapterDriverVersionBlocked(const void* self, const void* p0, void* p1) {
    using Fn = bool (*)(const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A624U)));
    return target(self, p0, p1);
}

// RVA 0x5A7BC; ?QueryBlockListDatabase@CDriverBlockList@@AEBA_NPEBGQEAGPEAKPEAX@Z; PDB internal.
[[nodiscard]] inline bool CDriverBlockList_QueryBlockListDatabase(const void* self, const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = bool (*)(const void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A7BCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5A8F0; ?GetHardwareProtection@CDXGISwapChain@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A8F0U)));
    return target(self, p0);
}

// RVA 0x5A920; ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A920U)));
    target(self);
}

// RVA 0x5A920; ?UCBreakCyclicReferences@CDXGISwapChain@@UEAAXXZ; PDB internal.
inline void CDXGISwapChain_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A920U)));
    target(self);
}

// RVA 0x5A940; ?HasDDAClient@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A940U)));
    return target(self);
}

// RVA 0x5A9D0; ?InitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A9D0U)));
    return target(self);
}

// RVA 0x5ACC0; ?SetFrontBufferRenderingMode@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ACC0U)));
    return target(self, p0);
}

// RVA 0x5AD90; ?GetPrivateData@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AD90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5ADA0; ?GetHwnd@CDXGISwapChain@@UEAAJPEAPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ADA0U)));
    return target(self, p0);
}

// RVA 0x5AE10; ?GetContainingOutput@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE10U)));
    return target(self, p0);
}

// RVA 0x5AE28; ?BuildBackBufferPrimaryDescs@CDXGISwapChain@@KAXPEAVCDXGIOutput@@PEAUIDXGIResource@@AEBUDXGI_MODE_DESC1@@IAEAVCDDI_PRIMARY_DESC@@3@Z; PDB internal.
inline void CDXGISwapChain_BuildBackBufferPrimaryDescs(void* p0, void* p1, const void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = void (*)(void*, void*, const void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AE28U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5AFB0; ??8@YA_NAEBUDXGI_DDI_MODE_DESC@@0@Z; PDB internal.
[[nodiscard]] inline bool global_operator(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AFB0U)));
    return target(p0, p1);
}

// RVA 0x5B120; ?Release@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B120U)));
    return target(self);
}

// RVA 0x5B1F0; ?GetDevice@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1F0U)));
    return target(self, p0, p1);
}

// RVA 0x5B24C; ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ; PDB internal.
inline void ProxyWindow_DestroyProxyWindowImpl(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B24CU)));
    target(self);
}

// RVA 0x5B310; ?GetVBlankEvent@CDXGIOutput@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B310U)));
    return target(self, p0);
}

// RVA 0x5B384; ?Convert@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIResource@@0PEAUISwapChainEffect@@@Z; PDB internal.
inline void CDXGISwapChainWrapper_Convert(void* self, void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B384U)));
    target(self, p0, p1, p2);
}

// RVA 0x5B684; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@V?$Valid@$0IIHKAACA@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____e34753aa17f966ad(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B684U)));
    return target(p0);
}

// RVA 0x5B6D0; ?GetServiceInfo@GPMHelper@@AEAAJPEAUGPMServiceInfo@@PEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t GPMHelper_GetServiceInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B6D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B9F8; ?SetPrimarySurfacePrivateData@@YAXPEAUIDXGIResource@@IAEBVCDDI_PRIMARY_DESC@@@Z; PDB internal.
inline void global_SetPrimarySurfacePrivateData(void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B9F8U)));
    target(p0, p1, p2);
}

// RVA 0x5BA60; ?GetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA60U)));
    return target(self, p0);
}

// RVA 0x5BAA0; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAA0U)));
    target(p0, p1, p2);
}

// RVA 0x5BAB0; ?DeviceCompletedHWNDFullscreenTransition@CD3D12Device@@UEAAXXZ; PDB internal.
inline void CD3D12Device_DeviceCompletedHWNDFullscreenTransition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__c940b4182f8e7266(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?LUCBeginLayerDestruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?ReleaseResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ReleaseResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0);
}

// RVA 0x5BAB0; ?SetTransitionalPrimaryResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_SetTransitionalPrimaryResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0);
}

// RVA 0x5BAB0; ?UCBreakCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?UCBreakCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?UCDestroy@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?UCEstablishCyclicReferences@CD3D12Fence@@UEAAXXZ; PDB internal.
inline void CD3D12Fence_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?UCEstablishCyclicReferences@CD3D12Resource@@UEAAXXZ; PDB internal.
inline void CD3D12Resource_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?Unmap@CD3D12Device@@UEAAXPEAUIDXGIResource@@I@Z; PDB internal.
inline void CD3D12Device_Unmap(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0, p1);
}

// RVA 0x5BAB0; ?Unmap@CSourceBitsDIBSection@@UEAAXXZ; PDB internal.
inline void CSourceBitsDIBSection_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self);
}

// RVA 0x5BAB0; ?enhance_reporting@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEAUTipReportingInfo@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___6b330f06eadf9e22(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0);
}

// RVA 0x5BAB0; ?enhance_reporting@test_data_interface@details@tip2@@UEAAXAEAUTipReportingInfo@@@Z; PDB internal.
inline void test_data_interface_enhance_reporting(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0);
}

// RVA 0x5BAB0; ?on_result@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEBUTipReportingInfo@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___cfffcd5e566e494e(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAB0U)));
    target(self, p0);
}

// RVA 0x5BACC; ?InitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__InitThread(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BACCU)));
    return target(self);
}

// RVA 0x5BBA0; ?QueryInterface@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x5BC8C; ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z; PDB internal.
[[nodiscard]] inline void* CModule_SDKLoadLibraryW(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC8CU)));
    return target(self, p0);
}

// RVA 0x5BEC4; ?TryTakeModeChangeLock@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_TryTakeModeChangeLock(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BEC4U)));
    return target(self);
}

// RVA 0x5BF38; ??$dxgi_check@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAAEAAC@@@V?$Valid@$0IAAAEAAD@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHKAAAF@@@VNoOp@@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@V7@@@@@YAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_dxgi_check_class_DXGIContract_class_Valid_0___class_Valid_-2147024809____db27d68395b9b9ed(std::uint32_t p0) {
    using Fn = std::uint32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF38U)));
    return target(p0);
}

// RVA 0x5BF90; ?GetParent@CDXGIOutput@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF90U)));
    return target(self, p0, p1);
}

// RVA 0x5C020; ?MapDesktopSurface@CDXGIOutputDuplication@@UEAAJPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C020U)));
    return target(self, p0);
}

// RVA 0x5C1D4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@V5@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_0a431dc0f710b3fa(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C1D4U)));
    return target(self);
}

// RVA 0x5C220; ?QueryInterface@?$CComContainedObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComContainedObject_class_CDXGISwapChainDWMLegacy__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C220U)));
    return target(self, p0, p1);
}

// RVA 0x5C270; ?SetPrivateFrameDuration@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C270U)));
    return target(self, p0, p1);
}

// RVA 0x5C290; ?CreateSharedHandle@CD3D12Fence@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Fence_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5C330; ??$UnspecifiedDMF@$03@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_4(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C330U)));
    return target(p0);
}

// RVA 0x5C340; ?AddRef@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C340U)));
    return target(self);
}

// RVA 0x5C380; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C380U)));
    return target(p0);
}

// RVA 0x5C380; ?WorkerThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@KAKPEAX@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__WorkerThread(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C380U)));
    return target(p0);
}

// RVA 0x5C760; ??$CopyDMF@$03@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_4(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C760U)));
    target(p0, p1);
}

// RVA 0x5C780; ??$CopyDMF@$00@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_1(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C780U)));
    target(p0, p1);
}

// RVA 0x5C790; ??$CopyDMF@$02@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_3(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C790U)));
    target(p0, p1);
}

// RVA 0x5C920; ?Release@SwapChainAssistant@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SwapChainAssistant_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C920U)));
    return target(self);
}

// RVA 0x5C94C; ?SafeAddUse@?$CMTUseCountedObjectRootEx@UILockOwner@@@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObjectRootEx_struct_ILockOwner__SafeAddUse(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C94CU)));
    return target(self);
}

// RVA 0x5C990; ?SetPrivateFrameDuration@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPrivateFrameDuration(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C990U)));
    return target(self, p0, p1);
}

// RVA 0x5CB40; ??$UnspecifiedDMF@$02@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_3(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB40U)));
    return target(p0);
}

// RVA 0x5CB50; ??$UnspecifiedDMF@$01@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_2(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB50U)));
    return target(p0);
}

// RVA 0x5CB60; ??$CopyDMF@$0A@@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_0(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB60U)));
    target(p0, p1);
}

// RVA 0x5CB80; ?GetDesc@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB80U)));
    return target(self, p0);
}

// RVA 0x5D060; ?D3DKMTEscape@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_ESCAPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D060U)));
    return target(self, p0);
}

// RVA 0x5D078; ?ETWRundown@CLazyModule@@QEAAXXZ; PDB internal.
inline void CLazyModule_ETWRundown(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D078U)));
    target(self);
}

// RVA 0x5D480; ?UCAddUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D480U)));
    return target(self);
}

// RVA 0x5D490; ?GetMonitorRect@CDXGIOutput@@QEAAXPEAUtagRECT@@@Z; PDB internal.
inline void CDXGIOutput_GetMonitorRect(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D490U)));
    target(self, p0);
}

// RVA 0x5D780; ?Delete@?$CUseCountedObject@VCD3D12Fence@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D780U)));
    target(p0);
}

// RVA 0x5D780; ?Delete@?$CUseCountedObject@VCD3D12Resource@@@@SAXPEAV1@@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__Delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D780U)));
    target(p0);
}

// RVA 0x5D780; ?UCDestroy@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CDelegatingUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D780U)));
    target(self);
}

// RVA 0x5D7B0; ?GetFrameStatistics@CDXGISwapChainDWMLegacy@@UEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D7B0U)));
    return target(self, p0);
}

// RVA 0x5D7D0; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D7D0U)));
    target(p0);
}

// RVA 0x5D7F0; ??$UnspecifiedDMF@$00@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_1(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D7F0U)));
    return target(p0);
}

// RVA 0x5DB00; ?AddRef@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB00U)));
    return target(self);
}

// RVA 0x5DB10; ?CreateProxyWindowImpl@ProxyWindow@@AEAAJAEBUCreationParams@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_CreateProxyWindowImpl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB10U)));
    return target(self, p0);
}

// RVA 0x5DDD0; ?Release@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DDD0U)));
    return target(self);
}

// RVA 0x5DE18; ?SetDecodeBuffer@CDXGISwapChain@@IEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CDXGISwapChain_SetDecodeBuffer(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DE18U)));
    target(self, p0);
}

// RVA 0x5DF84; ?EvalAvailability@StereoModuleData@@QEAAXXZ; PDB internal.
inline void StereoModuleData_EvalAvailability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF84U)));
    target(self);
}

// RVA 0x5E100; ?Release@?$CComCachedTearOffObject@VCDXGISwapChainDWMLegacy@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComCachedTearOffObject_class_CDXGISwapChainDWMLegacy__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E100U)));
    return target(self);
}

// RVA 0x5E210; ?GetRequiredIndirectDisplayUsage@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_GetRequiredIndirectDisplayUsage(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E210U)));
    return target(self);
}

// RVA 0x5E330; ?LOTryEnter@CLockOwner@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E330U)));
    return target(self);
}

// RVA 0x5E4C0; ?CreateSubresourceSurface@CD3D12Resource@@UEAAJIPEAPEAUIDXGISurface2@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSubresourceSurface(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5E4C0; ?GetContextResolver@CD3D12Device@@UEAAJPEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_GetContextResolver(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetCurrentResourceAndCommandQueue@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX01@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetCurrentResourceAndCommandQueue(void* self, const void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5E4C0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetDDIHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDDIHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetPrimaryDesc@CD3D12Resource@@UEAAJPEAXPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrimaryDesc(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5E4C0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetSharedHandle@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEA_K@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetSwapChainObject@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5E4C0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?GetUsage@?$CDXGIResourceImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJPEAI@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGIResourceImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?InsertImplicitSync@SwapChainAssistant@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t SwapChainAssistant_InsertImplicitSync(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self);
}

// RVA 0x5E4C0; ?Map@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_Map(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5E4C0; ?Map@CD3D12Resource@@UEAAJPEAUDXGI_MAPPED_RECT@@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Map(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5E4C0; ?PresentMultiplaneOverlay@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBU_DXGI_PRESENT_MULTIPLANE_OVERLAY@@PEAX@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentMultiplaneOverlay(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5E4C0; ?QueryScanoutCaps@CD3D12Device@@UEAAJPEAUIDXGIResource@@IIIPEAW4DXGI_INTERNAL_SCANOUT_FLAGS@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_QueryScanoutCaps(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5E4C0; ?SetDisplayMode@CD3D12Device@@UEAAJPEAUIDXGIResource@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?SetEvictionPriority@CD3D12Resource@@UEAAJI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetEvictionPriority(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?SetFrontBufferRenderingMode@CDXGISwapChain@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?SetHardwareProtection@CD3D12Device@@UEAAJPEAUIDXGIResource@@H@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_SetHardwareProtection(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5E4C0; ?SetPassthrough@CHDRConverter@@UEAAJH@Z; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?SetSwapChainInternal@CD3D12Resource@@UEAAJPEAUIDXGISwapChainInternal@@@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetSwapChainInternal(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self, p0);
}

// RVA 0x5E4C0; ?Unmap@CD3D12Resource@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_Unmap(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4C0U)));
    return target(self);
}

// RVA 0x5E4D0; ?EmulateScalingNone@CDXGISwapChain@@QEAAXAEAU_D3DKMT_PRESENT@@AEAU_D3DKMT_DIRTYREGIONS@@AEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_EmulateScalingNone(void* self, void* p0, void* p1, const void* p2) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4D0U)));
    target(self, p0, p1, p2);
}

// RVA 0x5E820; ?SupportsOverlays@CDXGIOutput@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E820U)));
    return target(self);
}

// RVA 0x5E8B8; ?TryCreateWatchdogThread@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_TryCreateWatchdogThread(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E8B8U)));
    target(self);
}

// RVA 0x5E9B0; ?PreferPhysicallyContiguous@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_PreferPhysicallyContiguous(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9B0U)));
    return target(self);
}

// RVA 0x5EA24; ?InitializeDX12InterfaceSupport@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_InitializeDX12InterfaceSupport(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EA24U)));
    target(self);
}

// RVA 0x5EBB0; ?NodeIndexFromQueue@@YAIPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_NodeIndexFromQueue(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EBB0U)));
    return target(p0);
}

// RVA 0x5EC04; ??$StretchScanline@$0BM@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EC04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5EC04; ??$StretchScanline@$0BN@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EC04U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5ECD0; ?Release@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGILightweightDevice__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ECD0U)));
    return target(self);
}

// RVA 0x5ED34; ?InferBackbufferDimensions@CDXGISwapChain@@IEAAXPEAUHWND__@@PEAI1_N@Z; PDB internal.
inline void CDXGISwapChain_InferBackbufferDimensions(void* self, void* p0, void* p1, void* p2, bool p3) {
    using Fn = void (*)(void*, void*, void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED34U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x5EEA0; ?GetCurrentBackBufferIndex@CDXGISwapChainDWMLegacy@@UEAAIXZ; PE export.
[[nodiscard]] inline std::uint32_t CDXGISwapChainDWMLegacy_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?GetRdpAdapter@CDXGIAdapter@@UEAAPEAUIDXGIAdapter1@@XZ; PE export.
[[nodiscard]] inline void* CDXGIAdapter_GetRdpAdapter(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?GetSharedHandleInternal@CD3D12Resource@@UEAAPEAXXZ; PE export.
[[nodiscard]] inline void* CD3D12Resource_GetSharedHandleInternal(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?IsDCOutstanding@CD3D12Resource@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CD3D12Resource_IsDCOutstanding(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?IsMaximumFrameLatencyReached@CD3D12Device@@UEAAHI@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_IsMaximumFrameLatencyReached(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self, p0);
}

// RVA 0x5EEA0; ?IsPassthrough@CHDRConverter@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CHDRConverter_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CDelegatingUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__aea98294038cb379(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGISwapChainApplicationClass__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?LUCCompleteLayerConstruction@?$CUseCountedObject@VCD3D12Resource@@@@UEAAJXZ; PE export.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Resource__LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5EEA0; ?PIXBeginCapture@@YAJIPEAX@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXBeginCapture(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(p0, p1);
}

// RVA 0x5EEA0; ?PIXEndCapture@@YAJH@Z; PE export.
[[nodiscard]] inline std::int32_t global_PIXEndCapture(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(p0);
}

// RVA 0x5EEA0; ?PIXGetCaptureState@@YAIXZ; PE export.
[[nodiscard]] inline std::uint32_t global_PIXGetCaptureState() {
    using Fn = std::uint32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target();
}

// RVA 0x5EEA0; ?RotateResourceIdentities@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEBQEAU2@I@Z; PE export.
[[nodiscard]] inline std::int32_t CD3D12Device_RotateResourceIdentities(void* self, void* p0, const void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5EEA0; ?SupportsOverlays@CDXGIHMDEmulatedOutput@@UEAAHXZ; PE export.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEA0U)));
    return target(self);
}

// RVA 0x5F380; ?GetControllingUnknown@?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy__GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F380U)));
    return target(self);
}

// RVA 0x5F380; ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChainApplicationClass_GetControllingUnknown(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F380U)));
    return target(self);
}

// RVA 0x5F780; ?ReleaseFrame@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F780U)));
    return target(self);
}

// RVA 0x5F950; ?GetDesc1@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F950U)));
    return target(self, p0);
}

// RVA 0x5FAC0; ?GetDesc2@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FAC0U)));
    return target(self, p0);
}

// RVA 0x5FB30; ?GetDesc3@CDXGIAdapter@@UEAAJPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_GetDesc3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB30U)));
    return target(self, p0);
}

// RVA 0x600E8; ?ApplyModeChangeOnLaunch@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyModeChangeOnLaunch(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x600E8U)));
    return target(self);
}

// RVA 0x602B8; ?EvaluateBufferUpgradeEligibility@CModule@@QEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool CModule_EvaluateBufferUpgradeEligibility(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x602B8U)));
    return target(self, p0);
}

// RVA 0x603D0; ?GetAppCompatString@@YAHPEA_KPEAD_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppCompatString(void* p0, void* p1, bool p2) {
    using Fn = std::int32_t (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x603D0U)));
    return target(p0, p1, p2);
}

// RVA 0x60978; ?GetEnabledMask@EffectsInfo@CDXGISwapChain@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t EffectsInfo_GetEnabledMask(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60978U)));
    return target(self);
}

// RVA 0x609F0; ?InitBufferUpgradeEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitBufferUpgradeEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x609F0U)));
    target(self);
}

// RVA 0x60B64; ?InitPresentEffectsDeviceApplicability@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsDeviceApplicability(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B64U)));
    target(self);
}

// RVA 0x60C64; ?InitPresentEffectsEligibility@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsEligibility(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60C64U)));
    target(self);
}

// RVA 0x612D0; ?InitWindowedSwapEffectUpgrade@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitWindowedSwapEffectUpgrade(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x612D0U)));
    target(self);
}

// RVA 0x61550; ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z; PDB internal.
inline void CModule_InsertFactory(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61550U)));
    target(self, p0);
}

// RVA 0x61704; ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ; PDB internal.
inline void CModule_QueryMaximizedWindowedFullscreen(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61704U)));
    target(self);
}

// RVA 0x622A0; ?FlipPresentCore@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CFlipPresentToDWM_struct_CDXGISwapChainWrapper__FlipPresentCore(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x622A0U)));
    return target(self);
}

// RVA 0x62CD0; ?FlipPresentToDWM@CDXGISwapChain@@IEAAJPEBU?$SPresentArgsCore@UCDXGISwapChainWrapper@@@@IIAEAIIPEBUtagRECT@@PEBUDXGI_SCROLL_RECT@@AEBUDXGI_INTERNAL_CONTENT_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_FlipPresentToDWM(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, const void* p5, const void* p6, const void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62CD0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x636A8; ?IsBufferUpgradeEligible@CDXGISwapChain@@QEBA_N_N0@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBufferUpgradeEligible(const void* self, bool p0, bool p1) {
    using Fn = bool (*)(const void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636A8U)));
    return target(self, p0, p1);
}

// RVA 0x63750; ?IsBufferUpgradeEnabled@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsBufferUpgradeEnabled(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63750U)));
    return target(self);
}

// RVA 0x637E8; ?SendStatusTelemetry@CDXGISwapChain@@IEBAX_N@Z; PDB internal.
inline void CDXGISwapChain_SendStatusTelemetry(const void* self, bool p0) {
    using Fn = void (*)(const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637E8U)));
    target(self, p0);
}

// RVA 0x64168; ?LogSwapChainCreationEvent@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_LogSwapChainCreationEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64168U)));
    target(self);
}

// RVA 0x64460; ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64460U)));
    return target(self, p0, p1);
}

// RVA 0x64558; ?EnsureTextureTableSize@CDXGIIndirectSwapChain@@AEAAJI_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_EnsureTextureTableSize(void* self, std::uint32_t p0, bool p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64558U)));
    return target(self, p0, p1);
}

// RVA 0x649DC; ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649DCU)));
    target(self);
}

// RVA 0x64ACC; ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ; PDB internal.
inline void CDXGIIndirectSwapChain_FlushDevice(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64ACCU)));
    target(self);
}

// RVA 0x64B54; ?FreeTableSlot@CDXGIIndirectSwapChain@@AEAAXI@Z; PDB internal.
inline void CDXGIIndirectSwapChain_FreeTableSlot(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B54U)));
    target(self, p0);
}

// RVA 0x64CD0; ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Open(void* self, void* p0, std::uint32_t p1, std::int32_t p2, const void* p3, void* p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64CD0U)));
    target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x650F0; ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x65380; ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65380U)));
    return target(self, p0, p1);
}

// RVA 0x65884; ?LogSwapChainStatus@CDXGITelemetryHelper@@QEAAXAEBUSwapChainStatus@1@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogSwapChainStatus(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65884U)));
    target(self, p0);
}

// RVA 0x66618; ?RemoveGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_RemoveGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66618U)));
    target(self, p0);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIActivationFactory@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IActivationFactory__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIClosable@Foundation@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__Foundation__IClosable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositionBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositionSurface@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurface__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositionSurfaceBrush@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionSurfaceBrush__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositionTarget@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositionTargetHostPartner@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositionTargetHostPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositor@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositor__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositorController@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__ICompositorController__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositorControllerStaticsPrivate@Private@Core@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Core__Private__ICompositorControllerSta_aced801b7b8e406e(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositorDesktopInterop@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__ICompositorDesktopInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICompositorInterop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ICompositorInterop__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIContainerVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IContainerVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UICoreWindow@Core@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Core__ICoreWindow__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDCompositionDesktopDevicePartner3@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDesktopDevicePartner3__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionDevice__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDCompositionTarget@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDCompositionVisualPartner@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IDCompositionVisualPartner__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIDesktopWindowTarget@Desktop@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__Desktop__IDesktopWindowTarget__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIInspectable@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IInspectable__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIMarshal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IMarshal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIRestrictedErrorInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IRestrictedErrorInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UISpriteVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__ISpriteVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIUnknown@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IUnknown__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIVisual2@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual2__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIVisual@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisual__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66A74; ?InternalRelease@?$ComPtr@UIVisualCollection@Composition@UI@Windows@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_Windows__UI__Composition__IVisualCollection__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A74U)));
    return target(self);
}

// RVA 0x66AA4; ?IsWinComp@CLazyModule@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CLazyModule_IsWinComp(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AA4U)));
    return target(self, p0);
}

// RVA 0x66AF4; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AF4U)));
    return target(self, p0);
}

// RVA 0x66AF4; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AF4U)));
    return target(self, p0);
}

// RVA 0x66AF4; ??4?$unique_refcntptr@UID3D11Texture2D@@$0A@@@QEAAPEAUID3D11Texture2D@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11Texture2D__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AF4U)));
    return target(self, p0);
}

// RVA 0x66AF4; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66AF4U)));
    return target(self, p0);
}

// RVA 0x66B20; ?UCUseReleaseReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseReleaseReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66B20U)));
    target(p0);
}

// RVA 0x66B80; ?QueryInterface@?$CUseCountedObject@VCD3D12Fence@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUseCountedObject_class_CD3D12Fence__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66B80U)));
    return target(self, p0, p1);
}

// RVA 0x66B98; ?Cleanup@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Cleanup(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66B98U)));
    target(self);
}

// RVA 0x66CBC; ??R?$unique_usecntptr_deleter@UID3D11DeviceContext5@@@@QEBAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11DeviceContext5__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66CBCU)));
    target(self, p0);
}

// RVA 0x66CBC; ??R?$unique_usecntptr_deleter@UID3D11Fence@@@@QEBAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_deleter_struct_ID3D11Fence__operator(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66CBCU)));
    target(self, p0);
}

// RVA 0x66D1C; ?Reset@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D1CU)));
    target(self);
}

// RVA 0x66D8C; ?WaitForIdle@EffectsInfo@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void EffectsInfo_WaitForIdle(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D8CU)));
    target(self);
}

// RVA 0x67600; ?QueryInterface@?$CComObject@VCDXGIOutputDuplication@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIOutputDuplication__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67600U)));
    return target(self, p0, p1);
}

// RVA 0x67620; ?ResizeTarget@CDXGISwapChain@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67620U)));
    return target(self, p0);
}

// RVA 0x67738; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IHKAAAI@@@V?$Valid@$0IIHKAAAF@@@V?$Valid@$0IIHGABHM@@@V?$Valid@$0IIHLAAAC@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHGAIGK@@@V?$Valid@$0IIHGAIHK@@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@VNoOp@@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2005270527___cla_b2b4459938059ba8(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67738U)));
    return target(self);
}

// RVA 0x678E0; ?FinalRelease@CDXGIOutputDuplication@@QEAAXXZ; PDB internal.
inline void CDXGIOutputDuplication_FinalRelease(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x678E0U)));
    target(self);
}

// RVA 0x67A68; ?ReleaseUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_ReleaseUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A68U)));
    target(p0);
}

// RVA 0x67B44; ?WaitForLinkConfigDone@CDXGIOutput@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_WaitForLinkConfigDone(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B44U)));
    return target(self);
}

// RVA 0x67D10; ??$WritePixel@$0FJ@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_89(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D10U)));
    target(p0, p1);
}

// RVA 0x67F50; ??$WritePixel@$0FH@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_87(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F50U)));
    target(p0, p1);
}

// RVA 0x67F50; ??$WritePixel@$0FI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_88(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F50U)));
    target(p0, p1);
}

// RVA 0x67F50; ??$WritePixel@$0FL@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_91(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67F50U)));
    target(p0, p1);
}

// RVA 0x67FF0; ?CreateInstance@?$TComObject@VCD3D12Device@@@@SAXAEBUTConstructorArgs@CD3D12Device@@PEAX1AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void TComObject_class_CD3D12Device__CreateInstance(const void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67FF0U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x680CC; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IAAHAAAF@@@V?$Valid@$0IIHKAAAE@@@V?$Valid@$0IIHKAACC@@@V?$Valid@$0IIHKAACI@@@V?$Valid@$0IIHKAADC@@@VNoOp@@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@V8@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_d8cb0cad72c45ec4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680CCU)));
    return target(self);
}

// RVA 0x684DC; ?CheckHybridCrossAdapterScanOutSupported@CDXGISwapChain@@QEAAXAEBUBACK_BUFFER_DESC@@@Z; PDB internal.
inline void CDXGISwapChain_CheckHybridCrossAdapterScanOutSupported(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x684DCU)));
    target(self, p0);
}

// RVA 0x686D0; ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_AcquireExclusiveModeMutex(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x686D0U)));
    return target(self);
}

// RVA 0x68BE0; ?CreateWindowedIntermediateProxy@CDXGISwapChain@@IEAAXXZ; PDB internal.
inline void CDXGISwapChain_CreateWindowedIntermediateProxy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68BE0U)));
    target(self);
}

// RVA 0x690BC; ?ReportJournal@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReportJournal(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x690BCU)));
    target(self);
}

// RVA 0x6918C; ?FindClosestMatchingModeValidate@CDXGIOutput@@QEAAXPEBXPEAX@Z; PDB internal.
inline void CDXGIOutput_FindClosestMatchingModeValidate(void* self, const void* p0, void* p1) {
    using Fn = void (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6918CU)));
    target(self, p0, p1);
}

// RVA 0x69480; ?UCUseAddReferenceCounter@@YAXPEAUIUnknown@@@Z; PDB internal.
inline void global_UCUseAddReferenceCounter(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69480U)));
    target(p0);
}

// RVA 0x69708; ?flip_compatible@CDDI_PRIMARY_DESC@@QEBA_NAEBV1@@Z; PDB internal.
[[nodiscard]] inline bool CDDI_PRIMARY_DESC_flip_compatible(const void* self, const void* p0) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69708U)));
    return target(self, p0);
}

// RVA 0x69748; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAFH@@@V?$Valid@$0IIHKAACG@@@V?$Valid@$0IIHKAAAB@@@V?$Valid@$0IIHKAAAE@@@VNoOp@@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@V6@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024809___cla_3026ed4bea6135eb(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69748U)));
    return target(self);
}

// RVA 0x697E0; ?CreateInstance@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@SAXAEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x697E0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x69920; ?ReturnCreatedFence@CD3D12Device@@AEAAJJPEAUID3D12Fence@@_NAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_ReturnCreatedFence(void* self, std::int32_t p0, void* p1, bool p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, bool, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69920U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x69A40; ?CheckDxgiDebugDll@@YAXXZ; PDB internal.
inline void global_CheckDxgiDebugDll() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69A40U)));
    target();
}

// RVA 0x69B14; ?ReleaseLastIndirectBuffer@CDXGISwapChain@@AEAAJIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReleaseLastIndirectBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69B14U)));
    return target(self, p0, p1);
}

// RVA 0x69BB4; ??B?$DXGIContractHr@V?$DXGIContract@V?$Valid@$0A@@@V?$Valid@$0IAAHAAAO@@@V?$Valid@$0IIHKAAAB@@@VNoOp@@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@V4@@@VDXGIContractHrBase@@@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DXGIContractHr_class_DXGIContract_class_Valid_0___class_Valid_-2147024882___cla_ce0bc14b51966bb4(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69BB4U)));
    return target(self);
}

// RVA 0x69D2C; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D2CU)));
    target(self, p0);
}

// RVA 0x69D70; ?Attach@?$CComPtrBase@VCD3D12Device@@@ATL@@QEAAXPEAVCD3D12Device@@@Z; PDB internal.
inline void CComPtrBase_class_CD3D12Device__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D70U)));
    target(self, p0);
}

// RVA 0x69E94; ?IsValidWindowMessage@NotificationRecord@NotificationRegistry@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool NotificationRecord_IsValidWindowMessage(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69E94U)));
    return target(self);
}

// RVA 0x69FC4; ?GetDeviceFlipExSemaphoreHandle@CDXGISwapChain@@QEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDeviceFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69FC4U)));
    return target(self);
}

// RVA 0x6A01C; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A01CU)));
    return target(self, p0);
}

// RVA 0x6A060; ??$Sample@$0BM@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_28(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A060U)));
    target(p0, p1);
}

// RVA 0x6A060; ??$Sample@$0BN@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_29(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A060U)));
    target(p0, p1);
}

// RVA 0x6A090; ?LogMultiSwapChainPresentEvent@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogMultiSwapChainPresentEvent(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A090U)));
    target(self);
}

// RVA 0x6A190; ?QueryInterface@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A190U)));
    return target(self, p0, p1);
}

// RVA 0x6A1A8; ?GetCurrentProxySurface@CDXGISwapChain@@IEAAPEAUIDXGIResource@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetCurrentProxySurface(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1A8U)));
    return target(self);
}

// RVA 0x6A1D4; ?IsTemporaryMonoSupportedImpl@CDXGISwapChain@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupportedImpl(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1D4U)));
    return target(self);
}

// RVA 0x6A200; ?ReleaseModeChangeLock@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ReleaseModeChangeLock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A200U)));
    target(self);
}

// RVA 0x6A270; ?_GetEntries@CDXGIOutput@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIOutput__GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A270U)));
    return target();
}

// RVA 0x6A298; ?ResolutionExceedsLimit@DetourBehaviors@@QEAA_NII@Z; PDB internal.
[[nodiscard]] inline bool DetourBehaviors_ResolutionExceedsLimit(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A298U)));
    return target(self, p0, p1);
}

// RVA 0x6A320; ?QueryInterface@?$TComObject@VCD3D12Device@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12Device__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A320U)));
    return target(self, p0, p1);
}

// RVA 0x6BCD0; ?DetourLoadImageHlp@@YAPEAU_DETOUR_SYM_INFO@@XZ; PDB internal.
[[nodiscard]] inline void* global_DetourLoadImageHlp() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BCD0U)));
    return target();
}

// RVA 0x6C9D0; ?detour_gen_brk@@YAPEAEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* global_detour_gen_brk(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C9D0U)));
    return target(p0, p1);
}

// RVA 0x6CA20; ?detour_is_code_filler@@YAKPEAE@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_detour_is_code_filler(void* p0) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA20U)));
    return target(p0);
}

// RVA 0x6DC70; ?CopyBytes@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytes(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DC70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DEF0; ?CopyBytesPrefix@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesPrefix(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DEF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DF30; ?CopyBytesSegment@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesSegment(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DF30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DF80; ?CopyBytesRax@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesRax(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DF80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DFD0; ?CopyBytesJump@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyBytesJump(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DFD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E040; ?Invalid@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Invalid(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E050; ?Copy0F@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E050U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E090; ?Copy0F78@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy0F78(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E090U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E0D0; ?Copy66@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy66(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E0D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E110; ?Copy67@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_Copy67(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E110U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E160; ?CopyF2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E160U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E1B0; ?CopyF3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E1B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E200; ?CopyF6@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF6(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E200U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E220; ?CopyF7@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyF7(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E220U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E240; ?CopyFF@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyFF(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E2E0; ?CopyVex2@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E2E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E310; ?CopyVex3@CDetourDis@@IEAAPEAEPEBUCOPYENTRY@1@PEAE1@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVex3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E310U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6E360; ?CopyVexCommon@CDetourDis@@IEAAPEAEEPEAE0@Z; PDB internal.
[[nodiscard]] inline void* CDetourDis_CopyVexCommon(void* self, std::uint8_t p0, void* p1, void* p2) {
    using Fn = void* (*)(void*, std::uint8_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70F60; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F60U)));
    target(p0, p1, p2);
}

// RVA 0x71CFC; ??Fatomic_ref_count@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t atomic_ref_count_operator--(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CFCU)));
    return target(self);
}

// RVA 0x721C0; ?UCDestroy@?$CMTUseCountedObject@V?$CDXGISwapChainDWMClass@VCDXGISwapChainDWMLegacy@@@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainDWMClass_class_CDXGISwapChainDWMLegacy____UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x721C0U)));
    target(self);
}

// RVA 0x721C0; ?UCDestroy@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x721C0U)));
    target(self);
}

// RVA 0x721C0; ?UCDestroy@?$CMTUseCountedObject@VCDXGISwapChainApplicationClass@@@@UEAAXXZ; PDB internal.
inline void CMTUseCountedObject_class_CDXGISwapChainApplicationClass__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x721C0U)));
    target(self);
}

// RVA 0x721C0; ?UCDestroy@?$CUseCountedObject@VCD3D12Fence@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x721C0U)));
    target(self);
}

// RVA 0x721C0; ?UCDestroy@?$CUseCountedObject@VCD3D12Resource@@@@UEAAXXZ; PDB internal.
inline void CUseCountedObject_class_CD3D12Resource__UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x721C0U)));
    target(self);
}

// RVA 0x73B48; ?close@?$handle_type@Ubstr_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__bstr_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B48U)));
    target(self);
}

// RVA 0x73B70; ?close@?$handle_type@Uheap_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__heap_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B70U)));
    target(self);
}

// RVA 0x73BB0; ?close@?$handle_type@Uhstring_traits@impl@winrt@@@winrt@@QEAAXXZ; PDB internal.
inline void handle_type_struct_winrt__impl__hstring_traits__close(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BB0U)));
    target(self);
}

// RVA 0x73C6C; ?create_hstring_on_heap@impl@winrt@@YAPEAUhstring_header@12@PEBGI@Z; PDB internal.
[[nodiscard]] inline void* impl_create_hstring_on_heap(void* self, const void* p0, std::uint32_t p1) {
    using Fn = void* (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73C6CU)));
    return target(self, p0, p1);
}

// RVA 0x73E44; ?precreate_hstring_on_heap@impl@winrt@@YAPEAUshared_hstring_header@12@I@Z; PDB internal.
[[nodiscard]] inline void* impl_precreate_hstring_on_heap(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E44U)));
    return target(self, p0);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIAgileObject@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileObject__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIAgileReference@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IAgileReference__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIContextCallback@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IContextCallback__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UILanguageExceptionErrorInfo2@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__ILanguageExceptionErrorInfo2__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIMarshal@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IMarshal__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__IRestrictedErrorInfo__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIActivationFactory@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IActivationF_e87fd08e6e1f177c(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@?$com_ptr@Utype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__abi_struct_winrt__Windows__Foundation__IUnknown__vo_0f4effcc872330b0(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x74144; ?unconditional_release_ref@IUnknown@Foundation@Windows@winrt@@AEAAXXZ; PDB internal.
inline void IUnknown_unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74144U)));
    target(self);
}

// RVA 0x7475C; ?Error@_com_error@@QEBAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t com_error_Error(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7475CU)));
    return target(self);
}

// RVA 0x74770; ?GetParent@CDXGIOutputDuplication@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74770U)));
    return target(self, p0, p1);
}

// RVA 0x74788; ?IsEqualObject@?$CComPtrBase@UIDXGISurface@@@ATL@@QEAA_NPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline bool CComPtrBase_struct_IDXGISurface__IsEqualObject(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74788U)));
    return target(self, p0);
}

// RVA 0x74820; ?UnMapDesktopSurface@CDXGIOutputDuplication@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutputDuplication_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74820U)));
    return target(self);
}

// RVA 0x748BC; ?WarpBeginSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpBeginSystemMemoryCreation(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748BCU)));
    target(self, p0);
}

// RVA 0x748F8; ?WarpEndSystemMemoryCreation@CDXGIOutputDuplication@@AEAAXPEAVIWarpPrivateAPI@@J@Z; PDB internal.
inline void CDXGIOutputDuplication_WarpEndSystemMemoryCreation(void* self, void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x748F8U)));
    target(self, p0, p1);
}

// RVA 0x74994; ?DxSecurityAttributesCreate@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesCreate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74994U)));
    target(p0);
}

// RVA 0x74B54; ?DxSecurityAttributesRelease@@YAXPEAU_DX_SECURITY_ATTRIBUTES@@@Z; PDB internal.
inline void global_DxSecurityAttributesRelease(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B54U)));
    target(p0);
}

// RVA 0x74C04; ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIMutexInSeparateThread_InitMutex(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74C04U)));
    return target(self, p0);
}

// RVA 0x74D7C; ?SetHandleIntegrityLevel@@YAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SetHandleIntegrityLevel(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74D7CU)));
    return target(p0, p1);
}

// RVA 0x754A4; ?ApplyDedicatedMemoryForUMA@@YAXPEAUDXGI_ADAPTER_DESC3@@@Z; PDB internal.
inline void global_ApplyDedicatedMemoryForUMA(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x754A4U)));
    target(p0);
}

// RVA 0x754FC; ?CreateInstance@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x754FCU)));
    return target(p0);
}

// RVA 0x759B0; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x759B0U)));
    return target(self, p0, p1);
}

// RVA 0x759B0; ?GetDevice@?$CDXGIDeviceSubObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIDeviceSubObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x759B0U)));
    return target(self, p0, p1);
}

// RVA 0x759D0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x759D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75AC4; ?IsD3D10Level9@@YA_NPEAUHINSTANCE__@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsD3D10Level9(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AC4U)));
    return target(p0);
}

// RVA 0x75AF0; ?MismatchedVendorLda@CDXGIBaseAdapter@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIBaseAdapter_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AF0U)));
    return target(self);
}

// RVA 0x75B10; ?QueryInterface@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGIHMDEmulatedOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B10U)));
    return target(self, p0, p1);
}

// RVA 0x75BD0; ?RegisterDestructionCallback@CDestructionNotifier@@UEAAJP6AXPEAX@Z0PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75CE0; ?Release@?$CComObject@VCDXGIHMDEmulatedOutput@@@ATL@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CComObject_class_CDXGIHMDEmulatedOutput__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CE0U)));
    return target(self);
}

// RVA 0x75F00; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75F00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75F1C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75F1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x76130; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIOutput6@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIOutput6__SetPr_347095ab25a2345f(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76130U)));
    return target(self, p0, p1);
}

// RVA 0x761C0; ?UnregisterDestructionCallback@CDestructionNotifier@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDestructionNotifier_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x761C0U)));
    return target(self, p0);
}

// RVA 0x7653C; ?next@OutputEnumerator@@QEAAPEBGXZ; PDB internal.
[[nodiscard]] inline const void* OutputEnumerator_next(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7653CU)));
    return target(self);
}

// RVA 0x76740; ??$CopyDMF@$01@@YAXAEAVCDXGIModeDesc@@AEBV0@@Z; PDB internal.
inline void global_CopyDMF_2(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76740U)));
    target(p0, p1);
}

// RVA 0x76750; ??$EqualDMF@$03@@YA_NAEBUCDXGIEnumeratedMode@@0@Z; PDB internal.
[[nodiscard]] inline bool global_EqualDMF_4(const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76750U)));
    return target(p0, p1);
}

// RVA 0x76780; ??$Sample@$09@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_10(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76780U)));
    target(p0, p1);
}

// RVA 0x76830; ??$Sample@$0BI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_24(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76830U)));
    target(p0, p1);
}

// RVA 0x768B0; ??$Sample@$0FH@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_87(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x768B0U)));
    target(p0, p1);
}

// RVA 0x768B0; ??$Sample@$0FL@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_91(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x768B0U)));
    target(p0, p1);
}

// RVA 0x76910; ??$Sample@$0FI@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_88(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76910U)));
    target(p0, p1);
}

// RVA 0x76970; ??$Sample@$0FJ@@@YAXPEAEPEAM@Z; PDB internal.
inline void global_Sample_89(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76970U)));
    target(p0, p1);
}

// RVA 0x769F8; ??$StretchScanline@$09$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x769F8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76A84; ??$StretchScanline@$09$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A84U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76B18; ??$StretchScanline@$09$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76B18; ??$StretchScanline@$09$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B18U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76BAC; ??$StretchScanline@$09$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76BACU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76C40; ??$StretchScanline@$09$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76C40U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76CD4; ??$StretchScanline@$09$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76CD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76CD4; ??$StretchScanline@$09$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76CD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76CD4; ??$StretchScanline@$09$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76CD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76D68; ??$StretchScanline@$09$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_10__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76D68U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76DFC; ??$StretchScanline@$0BI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76DFCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76E88; ??$StretchScanline@$0BI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76E88U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76F3C; ??$StretchScanline@$0BI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F3CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76F3C; ??$StretchScanline@$0BI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F3CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76FF0; ??$StretchScanline@$0BI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76FF0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x770A4; ??$StretchScanline@$0BI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770A4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77158; ??$StretchScanline@$0BI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77158U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77158; ??$StretchScanline@$0BI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77158U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77158; ??$StretchScanline@$0BI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77158U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7720C; ??$StretchScanline@$0BI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_24__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7720CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x772C0; ??$StretchScanline@$0BM@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x772C0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x772C0; ??$StretchScanline@$0BN@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x772C0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77364; ??$StretchScanline@$0BM@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77364U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77364; ??$StretchScanline@$0BN@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77364U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77430; ??$StretchScanline@$0BM@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77430U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77430; ??$StretchScanline@$0BM@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77430U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77430; ??$StretchScanline@$0BN@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77430U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77430; ??$StretchScanline@$0BN@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77430U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x774FC; ??$StretchScanline@$0BM@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x774FCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x774FC; ??$StretchScanline@$0BN@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x774FCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x775C8; ??$StretchScanline@$0BM@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_28__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x775C8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x775C8; ??$StretchScanline@$0BN@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_29__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x775C8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77694; ??$StretchScanline@$0FH@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77694U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77694; ??$StretchScanline@$0FL@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77694U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77780; ??$StretchScanline@$0FH@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77780U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77780; ??$StretchScanline@$0FL@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77780U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77894; ??$StretchScanline@$0FH@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77894U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77894; ??$StretchScanline@$0FH@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77894U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77894; ??$StretchScanline@$0FL@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77894U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77894; ??$StretchScanline@$0FL@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77894U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x779A8; ??$StretchScanline@$0FH@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x779A8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x779A8; ??$StretchScanline@$0FL@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x779A8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77ABC; ??$StretchScanline@$0FH@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77ABCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77ABC; ??$StretchScanline@$0FL@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77ABCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FH@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FH@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FH@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FL@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FL@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77BD0; ??$StretchScanline@$0FL@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BD0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77CE4; ??$StretchScanline@$0FH@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_87__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CE4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77CE4; ??$StretchScanline@$0FL@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_91__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CE4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77DF8; ??$StretchScanline@$0FI@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DF8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77ED0; ??$StretchScanline@$0FI@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77ED0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77FD4; ??$StretchScanline@$0FI@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x77FD4; ??$StretchScanline@$0FI@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77FD4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x780D8; ??$StretchScanline@$0FI@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x780D8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x781DC; ??$StretchScanline@$0FI@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781DCU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x782E0; ??$StretchScanline@$0FI@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x782E0; ??$StretchScanline@$0FI@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x782E0; ??$StretchScanline@$0FI@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782E0U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x783E4; ??$StretchScanline@$0FI@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_88__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783E4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x784E8; ??$StretchScanline@$0FJ@$09@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__10(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x784E8U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78574; ??$StretchScanline@$0FJ@$0BI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__24(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78574U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78608; ??$StretchScanline@$0FJ@$0BM@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__28(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78608U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78608; ??$StretchScanline@$0FJ@$0BN@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__29(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78608U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7869C; ??$StretchScanline@$0FJ@$0FF@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__85(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7869CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78730; ??$StretchScanline@$0FJ@$0FG@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__86(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78730U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FJ@$0FH@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__87(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FJ@$0FI@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__88(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x787C4; ??$StretchScanline@$0FJ@$0FL@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__91(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x787C4U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x78858; ??$StretchScanline@$0FJ@$0FJ@@@YAXPEAEII0II@Z; PDB internal.
inline void global_StretchScanline_89__89(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78858U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x788F0; ??$UnspecifiedDMF@$0A@@@YA_NAEBVCDXGIModeDesc@@@Z; PDB internal.
[[nodiscard]] inline bool global_UnspecifiedDMF_0(const void* p0) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x788F0U)));
    return target(p0);
}

// RVA 0x78900; ??$WritePixel@$09@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_10(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78900U)));
    target(p0, p1);
}

// RVA 0x789B0; ??$WritePixel@$0BI@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_24(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789B0U)));
    target(p0, p1);
}

// RVA 0x78A60; ??$WritePixel@$0BM@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_28(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A60U)));
    target(p0, p1);
}

// RVA 0x78A60; ??$WritePixel@$0BN@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_29(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A60U)));
    target(p0, p1);
}

// RVA 0x78B00; ??$WritePixel@$0FF@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_85(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B00U)));
    target(p0, p1);
}

// RVA 0x78B90; ??$WritePixel@$0FG@@@YAXPEAEPEBM@Z; PDB internal.
inline void global_WritePixel_86(void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B90U)));
    target(p0, p1);
}

// RVA 0x79A10; ?CloserDMF@?$CCloserDMF@$03@@UEBA_NAEBVCDXGIModeDesc@@0@Z; PDB internal.
[[nodiscard]] inline bool CCloserDMF_4__CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A10U)));
    return target(self, p0, p1);
}

// RVA 0x79A84; ?ConvertingRotatingStretchBlt@@YAXPEAVCSourceBits@@PEAUIDXGIResource@@PEBUSUBRESOURCE_BLT_MAP@@PEAUIDXGIFactory@@@Z; PDB internal.
inline void global_ConvertingRotatingStretchBlt(void* p0, void* p1, const void* p2, void* p3) {
    using Fn = void (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79A84U)));
    target(p0, p1, p2, p3);
}

// RVA 0x79D94; ?DestroyAllDuplicateOutputKernelContexts@CDXGIOutput@@QEAAXXZ; PDB internal.
inline void CDXGIOutput_DestroyAllDuplicateOutputKernelContexts(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D94U)));
    target(self);
}

// RVA 0x79DF0; ?DuplicateOutput1@CDXGIOutput@@UEAAJPEAUIUnknown@@IIPEBW4DXGI_FORMAT@@PEAPEAUIDXGIOutputDuplication@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79DF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x79E20; ?FindClosestMatchingMode1@CDXGIHMDEmulatedOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79E80; ?FindClosestMatchingMode1@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79F20; ?FindClosestMatchingModeFromDesktop@CDXGIOutput@@UEAAJPEBUDXGI_MODE_DESC1@@PEAU2@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x79FD0; ?GetDesc1@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79FD0U)));
    return target(self, p0);
}

// RVA 0x7A000; ?GetDesc@CDXGIHMDEmulatedOutput@@UEAAJPEAUDXGI_OUTPUT_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIHMDEmulatedOutput_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A000U)));
    return target(self, p0);
}

// RVA 0x7A030; ?GetDesc@CSourceBitsDIBSection@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsDIBSection_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A030U)));
    target(self, p0);
}

// RVA 0x7A050; ?GetDesc@CSourceBitsExistingDXGISurface@@UEAAXPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A050U)));
    target(self, p0);
}

// RVA 0x7A080; ?GetDisplaySurfaceData1@CDXGIOutput@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A080U)));
    return target(self, p0);
}

// RVA 0x7A0A0; ?GetDisplaySurfaceData@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A0A0U)));
    return target(self, p0);
}

// RVA 0x7AA5C; ?GetDisplaySurfaceDataForDIB@CDXGIOutput@@QEAAJPEAVCDXGISurfaceDIBSection@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetDisplaySurfaceDataForDIB(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AA5CU)));
    return target(self, p0);
}

// RVA 0x7AD50; ?GetGammaControl@CDXGIOutput@@UEAAJPEAUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD50U)));
    return target(self, p0);
}

// RVA 0x7AED0; ?GetHMonitor@CDXGIHMDEmulatedOutput@@UEAAPEAUHMONITOR__@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGIHMDEmulatedOutput_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AED0U)));
    return target(self);
}

// RVA 0x7AEE0; ?GetOwnerDevice@CDXGIOutput@@AEAAJPEAPEAUIDXGIDeviceInternal3@@PEAPEAUILockOwner@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetOwnerDevice(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AEE0U)));
    return target(self, p0, p1);
}

// RVA 0x7AFA0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AFA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7AFA0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AFA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7AFA0; ?GetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AFA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7B0A0; ?GetStereoCaps@CDXGIOutput@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_GetStereoCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B0A0U)));
    return target(self, p0);
}

// RVA 0x7B100; ?IsCompatibleWithDevice@@YA_NPEAUIUnknown@@PEAUIDXGIDeviceSubObject@@@Z; PDB internal.
[[nodiscard]] inline bool global_IsCompatibleWithDevice(void* p0, void* p1) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B100U)));
    return target(p0, p1);
}

// RVA 0x7B190; ?IsGetDescCacheDirty@CDXGIOutput@@SA_NKKAEAUDXGI_OUTPUT_DESC1@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsGetDescCacheDirty(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = bool (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B190U)));
    return target(p0, p1, p2);
}

// RVA 0x7B1D8; ?IsInternalTopology@CDXGIOutput@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIOutput_IsInternalTopology(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B1D8U)));
    return target(self);
}

// RVA 0x7B280; ?Map@CSourceBitsDIBSection@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsDIBSection_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B280U)));
    target(self, p0, p1);
}

// RVA 0x7B2A0; ?Map@CSourceBitsExistingDXGISurface@@UEAAXIPEAUDXGI_MAPPED_RECT@@@Z; PDB internal.
inline void CSourceBitsExistingDXGISurface_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B2A0U)));
    target(self, p0, p1);
}

// RVA 0x7B2F0; ?ModifyGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_RGB@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B2F0U)));
    return target(self, p0, p1);
}

// RVA 0x7B400; ?OverwriteRef@CDXGIOutput@@QEAAXPEAVCDXGIAdapter@@@Z; PDB internal.
inline void CDXGIOutput_OverwriteRef(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B400U)));
    target(self, p0);
}

// RVA 0x7B520; ?QueryInterface@?$CDXGIIUnknownNotifier@VCDXGISwapChain@@VCDXGIFactory@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B520U)));
    return target(self, p0, p1);
}

// RVA 0x7B520; ?QueryInterface@?$CDXGIIUnknownNotifier@XVCDXGIOutput@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B520U)));
    return target(self, p0, p1);
}

// RVA 0x7B580; ?ResolvingNonConvertingCopy@@YAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1PEBUSUBRESOURCE_BLT_MAP@@@Z; PDB internal.
inline void global_ResolvingNonConvertingCopy(void* p0, void* p1, void* p2, const void* p3) {
    using Fn = void (*)(void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B580U)));
    target(p0, p1, p2, p3);
}

// RVA 0x7B780; ?SetDisplaySurface@CDXGIOutput@@UEAAJPEAUIDXGISurface@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B780U)));
    return target(self, p0);
}

// RVA 0x7B858; ?SetGamma@CDXGIOutput@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGamma(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B858U)));
    return target(self, p0);
}

// RVA 0x7B950; ?SetGammaControl@CDXGIOutput@@UEAAJPEBUDXGI_GAMMA_CONTROL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B950U)));
    return target(self, p0);
}

// RVA 0x7BAF0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7BAF0; ?SetPrivateData@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7BAF0; ?SetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7BB0C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIFactory7@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIFactory7__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7BB0C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___489697e8e60145c9(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7BB0C; ?SetPrivateDataHelper@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___eda45c36a695d888(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB0CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x7BD30; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice___96ab26afe3a2fe34(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD30U)));
    return target(self, p0, p1);
}

// RVA 0x7BD30; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGIOutputDuplication@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGIOutputDuplication___b25c83b6edb1088b(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD30U)));
    return target(self, p0, p1);
}

// RVA 0x7BD60; ?TakeOwnership@CDXGIOutput@@UEAAJPEAUIUnknown@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIOutput_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD60U)));
    return target(self, p0, p1);
}

// RVA 0x7BE50; ?Unmap@CSourceBitsExistingDXGISurface@@UEAAXXZ; PDB internal.
inline void CSourceBitsExistingDXGISurface_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE50U)));
    target(self);
}

// RVA 0x7BE88; ?gammaToLinear@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_gammaToLinear(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE88U)));
    return target(p0);
}

// RVA 0x7BEC4; ?linearToGamma@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_linearToGamma(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BEC4U)));
    return target(p0);
}

// RVA 0x7BFC4; ?toFloat32_AsUINT32Bits@float16@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t float16_toFloat32_AsUINT32Bits(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BFC4U)));
    return target(self);
}

// RVA 0x7ECF0; ??4?$ComPtr@UIDCompositionDevice@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionDevice__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECF0U)));
    return target(self, p0);
}

// RVA 0x7ECF0; ??4?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAAEAV012@AEBV012@@Z; PDB internal.
[[nodiscard]] inline void* ComPtr_struct_IDCompositionVisual__operator(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECF0U)));
    return target(self, p0);
}

// RVA 0x7EDE4; ??4?$com_ptr@UIRestrictedErrorInfo@impl@winrt@@@winrt@@QEAAAEAU01@$$QEAU01@@Z; PDB internal.
[[nodiscard]] inline void* com_ptr_struct_winrt__impl__IRestrictedErrorInfo__operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EDE4U)));
    return target(self, p0);
}

// RVA 0x7EDE4; ??4IUnknown@Foundation@Windows@winrt@@QEAAAEAU0123@$$QEAU0123@@Z; PDB internal.
[[nodiscard]] inline void* IUnknown_operator(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EDE4U)));
    return target(self, p0);
}

// RVA 0x7EE84; ??RAsyncActionCompletedHandler@Foundation@Windows@winrt@@QEBA@AEBUIAsyncAction@123@AEBW4AsyncStatus@123@@Z; PDB internal.
inline void AsyncActionCompletedHandler_operator(const void* self, const void* p0, const void* p1) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE84U)));
    target(self, p0, p1);
}

// RVA 0x7EFEC; ?AddAppCompatPolicy@@YAXPEBGPEBU_EVENT_DESCRIPTOR@@0@Z; PDB internal.
inline void global_AddAppCompatPolicy(const void* p0, const void* p1, const void* p2) {
    using Fn = void (*)(const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFECU)));
    target(p0, p1, p2);
}

// RVA 0x7F270; ?AddAppCompatPolicyForModeChangeOnLaunch@@YAXXZ; PDB internal.
inline void global_AddAppCompatPolicyForModeChangeOnLaunch() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F270U)));
    target();
}

// RVA 0x7F390; ?AddCommonRGSReplacements@?$CAtlModuleT@VCModule@@@ATL@@UEAAJPEAUIRegistrarBase@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModuleT_class_CModule__AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F390U)));
    return target(self, p0);
}

// RVA 0x7F3C0; ?AddRef@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_b6e715c0a46d69a1(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3C0U)));
    return target(self);
}

// RVA 0x7F3E0; ?AddRef@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_de608639e10bb673(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3E0U)));
    return target(self);
}

// RVA 0x7F460; ?AddRef@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F460U)));
    return target(self);
}

// RVA 0x7F480; ?AddRef@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F480U)));
    return target(self);
}

// RVA 0x7F4B0; ?AddRef@?$TComObject@VCD3D12Device@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12Device__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4B0U)));
    return target(self);
}

// RVA 0x7F4B0; ?AddRef@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4B0U)));
    return target(self);
}

// RVA 0x7F4C4; ?ApplyModeChangeOnLaunchPreference@CModule@@QEAAXAEAW4ModeChangeOnLaunchType@@@Z; PDB internal.
inline void CModule_ApplyModeChangeOnLaunchPreference(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4C4U)));
    target(self, p0);
}

// RVA 0x7F554; ?ApplyResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ApplyResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F554U)));
    return target(self);
}

// RVA 0x7F718; ?AtlCallTermFunc@ATL@@YAXPEAU_ATL_MODULE70@1@@Z; PDB internal.
inline void ATL_AtlCallTermFunc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F718U)));
    target(self, p0);
}

// RVA 0x7F794; ?Attach@?$CComPtrBase@UID3D12CommandQueue@@@ATL@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12CommandQueue__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F794U)));
    target(self, p0);
}

// RVA 0x7F794; ?Attach@?$CComPtrBase@UID3D12Fence@@@ATL@@QEAAXPEAUID3D12Fence@@@Z; PDB internal.
inline void CComPtrBase_struct_ID3D12Fence__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F794U)));
    target(self, p0);
}

// RVA 0x7F794; ?Attach@?$CComPtrBase@UIDXGIResource@@@ATL@@QEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CComPtrBase_struct_IDXGIResource__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F794U)));
    target(self, p0);
}

// RVA 0x7F794; ?Attach@?$ComPtr@UIDCompositionVisual@@@WRL@Microsoft@@QEAAXPEAUIDCompositionVisual@@@Z; PDB internal.
inline void ComPtr_struct_IDCompositionVisual__Attach(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F794U)));
    target(self, p0);
}

// RVA 0x7F7D0; ?CanCastTo@?$ImplementsHelper@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00U?$ImplementsMarker@VFtmBase@WRL@Microsoft@@@Details@23@@Details@WRL@Microsoft@@IEAAJAEBU_GUID@@PEAPEAXPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t ImplementsHelper_struct_Microsoft__WRL__RuntimeClassFlags_2___1__struct_Microso_dadeffe4ccc32605(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F7D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F938; ?ClearResolutionFilterQuirks@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ClearResolutionFilterQuirks(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F938U)));
    return target(self);
}

// RVA 0x7F9E0; ?CompatShimExists@CModule@@AEAA_NPEBD@Z; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimExists(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F9E0U)));
    return target(self, p0);
}

// RVA 0x7FA50; ?CompatShimLoggingEnabled@CModule@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_CompatShimLoggingEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA50U)));
    return target(self);
}

// RVA 0x7FB7C; ?ConfigureRelativeSize@DCompositionInfo@CLazyModule@@CAJPEAUIVisual@Composition@UI@Windows@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_ConfigureRelativeSize(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FB7CU)));
    return target(p0);
}

// RVA 0x7FC50; ?D3DKMTCacheHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTCacheHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC50U)));
    return target(self, p0);
}

// RVA 0x7FC90; ?D3DKMTGetCachedHybridQueryValue@CDXGKernelEnumeration@@UEAAJPEAU_D3DKMT_HYBRID_LIST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTGetCachedHybridQueryValue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC90U)));
    return target(self, p0);
}

// RVA 0x7FCD0; ?D3DKMTQueryAdapterInfo@CDXGKernelEnumeration@@UEAAJPEBU_D3DKMT_QUERYADAPTERINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_D3DKMTQueryAdapterInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FCD0U)));
    return target(self, p0);
}

// RVA 0x7FD10; ?DXGIDumpJournal@@YAXP6AXPEBD@Z@Z; PE export.
inline void global_DXGIDumpJournal(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD10U)));
    target(p0);
}

// RVA 0x7FD90; ?DXGIGetDebugInterface1Impl@@YAJIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DXGIGetDebugInterface1Impl(std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FD90U)));
    return target(p0, p1, p2);
}

// RVA 0x7FE54; ?DXGIOutputMessage@@YAXP6AXPEBD@ZIKKPEAX0@Z; PDB internal.
inline void global_DXGIOutputMessage(const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, const void* p5) {
    using Fn = void (*)(const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FE54U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7FF58; ?DestroySprite@DCompositionInfo@CLazyModule@@AEAAX_N@Z; PDB internal.
inline void DCompositionInfo_DestroySprite(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FF58U)));
    target(self, p0);
}

// RVA 0x80010; ?DisconnectObject@FtmBase@WRL@Microsoft@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80010U)));
    return target(self, p0);
}

// RVA 0x80040; ?DisconnectObject@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80040U)));
    return target(self, p0);
}

// RVA 0x80064; ?DoModeChangeOnLaunch@@YA_NPEAUCompatShimModeChangeInfo@@@Z; PDB internal.
[[nodiscard]] inline bool global_DoModeChangeOnLaunch(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80064U)));
    return target(p0);
}

// RVA 0x802E8; ?ETWWrite@CDXGISwapChain@@QEAAXXZ; PDB internal.
inline void CDXGISwapChain_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x802E8U)));
    target(self);
}

// RVA 0x806CC; ?EnsureDxDbMetadata@CModule@@QEAAXXZ; PDB internal.
inline void CModule_EnsureDxDbMetadata(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x806CCU)));
    target(self);
}

// RVA 0x80774; ?EnsureModeChangeOnLaunchPreference@CModule@@QEAAXXZ; PDB internal.
inline void CModule_EnsureModeChangeOnLaunchPreference(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80774U)));
    target(self);
}

// RVA 0x807D0; ?EnsureModeChangeShim@CModule@@QEAAXXZ; PDB internal.
inline void CModule_EnsureModeChangeShim(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x807D0U)));
    target(self);
}

// RVA 0x80834; ?EnsureSprite@DCompositionInfo@CLazyModule@@AEAAJ_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_EnsureSprite(void* self, bool p0) {
    using Fn = std::int32_t (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80834U)));
    return target(self, p0);
}

// RVA 0x809D8; ?EnsureStackSnapshot@?$DelegateTraits@$0?0@WRL@Microsoft@@SAXJ@Z; PDB internal.
inline void DelegateTraits_-1__EnsureStackSnapshot(std::int32_t p0) {
    using Fn = void (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x809D8U)));
    target(p0);
}

// RVA 0x80A88; ?FindAutoSRPackageInfo@@YAJPEADPEA_KPEAUPACKAGE_VERSION@@PEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindAutoSRPackageInfo(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80A88U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x80C3C; ?FindPackagePathAndInfo@@YAJPEBGPEADPEA_KPEAUPACKAGE_VERSION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindPackagePathAndInfo(const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80C3CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x82530; ?GetCompatShimInfo@CModule@@QEAAXPEAUDXGI_COMPATSHIM_INFO@@@Z; PDB internal.
inline void CModule_GetCompatShimInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82530U)));
    target(self, p0);
}

// RVA 0x83658; ?GetExtensionProperties@@YAJPEBDPEAUDIRECTSR_EXT_PROPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetExtensionProperties(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83658U)));
    return target(p0, p1);
}

// RVA 0x83700; ?GetGITPtr@CAtlModule@ATL@@UEAAJPEAPEAUIGlobalInterfaceTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83700U)));
    return target(self, p0);
}

// RVA 0x837B0; ?GetLockCount@CAtlModule@ATL@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CAtlModule_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x837B0U)));
    return target(self);
}

// RVA 0x837C0; ?GetMarshalSizeMax@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x837C0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x83820; ?GetMarshalSizeMax@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83820U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x83A80; ?GetSwapChainByCompositionSurface@CLazyModule@@QEAAPEAVCDXGISwapChain@@PEAX@Z; PDB internal.
[[nodiscard]] inline void* CLazyModule_GetSwapChainByCompositionSurface(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83A80U)));
    return target(self, p0);
}

// RVA 0x83B00; ?GetTargetForModeChangePref@@YAJIPEAH00@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTargetForModeChangePref(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83B00U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x83FD0; ?GetUnmarshalClass@FtmBase@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAXK1KPEAU4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83FD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x84030; ?GetUnmarshalClass@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@PEAXI3IPEAU74@@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84030U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x84090; ?GetWeakReference@?$weak_source@$00$00@impl@winrt@@UEAAHPEAPEAUIWeakReference@23@@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__GetWeakReference(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84090U)));
    return target(self, p0);
}

// RVA 0x840DC; ?HasAnyHdrOutputPaths@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool global_HasAnyHdrOutputPaths() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x840DCU)));
    return target();
}

// RVA 0x84418; ?InitDedicatedMemoryForUMA@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitDedicatedMemoryForUMA(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84418U)));
    target(self);
}

// RVA 0x844BC; ?InitPresentEffectsPackageVersion@CModule@@QEAAXXZ; PDB internal.
inline void CModule_InitPresentEffectsPackageVersion(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x844BCU)));
    target(self);
}

// RVA 0x84680; ?Invoke@?$delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHPEAXH@Z; PDB internal.
[[nodiscard]] inline std::int32_t delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHandler__class__3ed84069f14d54f4(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84680U)));
    return target(self, p0, p1);
}

// RVA 0x848FC; ?IsPresentEffectsPackagePresent@CModule@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsPresentEffectsPackagePresent(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x848FCU)));
    return target(self);
}

// RVA 0x84950; ?IsSelfhostModeEnabled@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsSelfhostModeEnabled(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84950U)));
    return target(self);
}

// RVA 0x849C8; ?IsSystemOrNonGameProcess@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsSystemOrNonGameProcess(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x849C8U)));
    return target(self);
}

// RVA 0x84CC0; ?IsUwpApp@CModule@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CModule_IsUwpApp(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84CC0U)));
    return target(self);
}

// RVA 0x84D20; ?LoadEffects@CModule@@QEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CModule_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84D20U)));
    return target(self, p0);
}

// RVA 0x85180; ?MarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85180U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x851E0; ?MarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@2I2I@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851E0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x85340; ?QueryInterface@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_1a54307806944dfa(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85340U)));
    return target(self, p0, p1);
}

// RVA 0x853E0; ?QueryInterface@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_8998870e92d65a50(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853E0U)));
    return target(self, p0, p1);
}

// RVA 0x85450; ?QueryInterface@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85450U)));
    return target(self, p0, p1);
}

// RVA 0x854E0; ?QueryInterface@?$weak_source@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_source_1__1__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x854E0U)));
    return target(self, p0, p1);
}

// RVA 0x85540; ?QueryInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85540U)));
    return target(self, p0, p1);
}

// RVA 0x8557C; ?ReapplyLaunchMode@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_ReapplyLaunchMode(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8557CU)));
    return target(self);
}

// RVA 0x855C8; ?RegisterDetourCall@CModule@@QEAAXAEBUDetourCallInfo@@@Z; PDB internal.
inline void CModule_RegisterDetourCall(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x855C8U)));
    target(self, p0);
}

// RVA 0x85690; ?Release@?$RuntimeClassImpl@U?$RuntimeClassFlags@$01@WRL@Microsoft@@$00$0A@$0A@U?$Implements@U?$RuntimeClassFlags@$01@WRL@Microsoft@@U?$ITypedEventHandler@PEAVCompositorController@Core@Composition@UI@Windows@@PEAUIInspectable@@@Foundation@Windows@@VFtmBase@23@@23@@Details@WRL@Microsoft@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t RuntimeClassImpl_struct_Microsoft__WRL__RuntimeClassFlags_2___1__0__0__struct_M_c15dc4ec3f986276(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85690U)));
    return target(self);
}

// RVA 0x85700; ?Release@?$implements_delegate@UAsyncActionCompletedHandler@Foundation@Windows@winrt@@V<lambda_16e90beb890bb5a0f3e760349136ba81>@@@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_struct_winrt__Windows__Foundation__AsyncActionCompletedHand_bcbab7ed2d41c354(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85700U)));
    return target(self);
}

// RVA 0x857D0; ?Release@?$weak_ref@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x857D0U)));
    return target(self);
}

// RVA 0x85820; ?Release@?$weak_source@$00$00@impl@winrt@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_source_1__1__Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85820U)));
    return target(self);
}

// RVA 0x85850; ?Release@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t marshaler_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85850U)));
    return target(self);
}

// RVA 0x858A0; ?ReleaseMarshalData@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x858A0U)));
    return target(self, p0);
}

// RVA 0x858D0; ?ReleaseMarshalData@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x858D0U)));
    return target(self, p0);
}

// RVA 0x858F4; ?RemoveAllComposition@DCompositionInfo@CLazyModule@@QEAAXXZ; PDB internal.
inline void DCompositionInfo_RemoveAllComposition(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x858F4U)));
    target(self);
}

// RVA 0x859C8; ?RemoveAppCompatPolicy@@YAXPEAPEBGIPEBG@Z; PDB internal.
inline void global_RemoveAppCompatPolicy(const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = void (*)(const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x859C8U)));
    target(p0, p1, p2);
}

// RVA 0x85C88; ?RemoveAppCompatPolicyForModeChangeOnLaunch@@YAXXZ; PDB internal.
inline void global_RemoveAppCompatPolicyForModeChangeOnLaunch() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85C88U)));
    target();
}

// RVA 0x85CEC; ?RemoveComposition@DCompositionInfo@CLazyModule@@QEAAJ_NPEA_N@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_RemoveComposition(void* self, bool p0, void* p1) {
    using Fn = std::int32_t (*)(void*, bool, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85CECU)));
    return target(self, p0, p1);
}

// RVA 0x866F4; ?ResetCompatValues@CModule@@QEAAXXZ; PDB internal.
inline void CModule_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x866F4U)));
    target(self);
}

// RVA 0x86760; ?Resolve@?$weak_ref@$00$00@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t weak_ref_1__1__Resolve(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86760U)));
    return target(self, p0, p1);
}

// RVA 0x867A4; ?SafeDecrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeDecrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867A4U)));
    return target(self, p0);
}

// RVA 0x867A4; ?SafeUnknownDecrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownDecrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867A4U)));
    return target(self, p0);
}

// RVA 0x867D0; ?SafeIncrementReferenceMultiThread@ATL@@YAKPECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ATL_SafeIncrementReferenceMultiThread(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867D0U)));
    return target(self, p0);
}

// RVA 0x867D0; ?SafeUnknownIncrementReference@Details@WRL@Microsoft@@YAKAECJ@Z; PDB internal.
[[nodiscard]] inline std::uint32_t Details_SafeUnknownIncrementReference(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867D0U)));
    return target(self, p0);
}

// RVA 0x86800; ?SetSwapChain@DCompositionInfo@CLazyModule@@AEAAJPEBVCDXGISwapChain@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_SetSwapChain(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86800U)));
    return target(self, p0);
}

// RVA 0x869F0; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4MUTEX_COMMANDS@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869F0U)));
    return target(self);
}

// RVA 0x869F0; ?ShouldExitThread@?$ThreadAffinitizedWorkerThread@W4ProxyWindowCommands@@@@MEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_ProxyWindowCommands__ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869F0U)));
    return target(self);
}

// RVA 0x869FC; ?ShouldShowNotification@CModule@@QEAA_NKK@Z; PDB internal.
[[nodiscard]] inline bool CModule_ShouldShowNotification(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = bool (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869FCU)));
    return target(self, p0, p1);
}

// RVA 0x86B4C; ?ShowNotification@CModule@@QEAAXK@Z; PDB internal.
inline void CModule_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86B4CU)));
    target(self, p0);
}

// RVA 0x870E0; ?UnmarshalInterface@FtmBase@WRL@Microsoft@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FtmBase_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x870E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x87110; ?UnmarshalInterface@marshaler@?1??make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@34@PEAPEAX@Z@UEAAHPEAXAEBUguid@4@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t marshaler_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87110U)));
    return target(self, p0, p1, p2);
}

// RVA 0x87140; ?UpdateComposition@DCompositionInfo@CLazyModule@@QEAAJPEBVCDXGISwapChain@@PEAUHWND__@@PEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DCompositionInfo_UpdateComposition(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87140U)));
    return target(self, p0, p1, p2);
}

// RVA 0x877A0; ?UpdateGlobalDCompositionInfo@CLazyModule@@QEAAXPEBVCDXGISwapChain@@@Z; PDB internal.
inline void CLazyModule_UpdateGlobalDCompositionInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x877A0U)));
    target(self, p0);
}

// RVA 0x87D80; ?UpdateHMDEmulationStatus@@YAJ_N@Z; PE export.
[[nodiscard]] inline std::int32_t global_UpdateHMDEmulationStatus(bool p0) {
    using Fn = std::int32_t (*)(bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87D80U)));
    return target(p0);
}

// RVA 0x87DE8; ?UpdateSystemPowerStatus@CModule@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CModule_UpdateSystemPowerStatus(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87DE8U)));
    return target(self);
}

// RVA 0x87E50; ?WindowedSwapEffectUpgradeWriteApplicableFlag@CModule@@QEAAXXZ; PDB internal.
inline void CModule_WindowedSwapEffectUpgradeWriteApplicableFlag(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87E50U)));
    target(self);
}

// RVA 0x89690; ?decrement_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_decrement_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89690U)));
    return target(self);
}

// RVA 0x8969C; ?decrement_strong@?$weak_ref@$00$00@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t weak_ref_1__1__decrement_strong(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8969CU)));
    return target(self);
}

// RVA 0x896D0; ?fallback_submit_threadpool_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_fallback_submit_threadpool_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x896D0U)));
    target(self, p0, p1);
}

// RVA 0x89B38; ?hresult_from_win32@impl@winrt@@YAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_hresult_from_win32(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B38U)));
    return target(self, p0);
}

// RVA 0x89B50; ?increment_reference@implements_delegate_base@impl@winrt@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_increment_reference(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B50U)));
    return target(self);
}

// RVA 0x89B64; ?make_marshaler@impl@winrt@@YAHPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@12@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_make_marshaler(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89B64U)));
    return target(self, p0, p1);
}

// RVA 0x89F34; ?query_interface@implements_delegate_base@impl@winrt@@QEAAIAEBUguid@3@PEAPEAXPEAUtype@?$abi@UIUnknown@Foundation@Windows@winrt@@X@23@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t implements_delegate_base_query_interface(void* self, const void* p0, void* p1, void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(void*, const void*, void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89F34U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8A0E0; ?report_failed_invoke@impl@winrt@@YA_NXZ; PDB internal.
[[nodiscard]] inline bool impl_report_failed_invoke(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0E0U)));
    return target(self);
}

// RVA 0x8A270; ?resume_apartment_callback@impl@winrt@@YAHPEAUcom_callback_args@12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t impl_resume_apartment_callback(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A270U)));
    return target(self, p0);
}

// RVA 0x8A390; ?resume_background_callback@impl@winrt@@YAXPEAX0@Z; PDB internal.
inline void impl_resume_background_callback(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A390U)));
    target(self, p0, p1);
}

// RVA 0x8A6A4; ?throw_last_error@winrt@@YAXAEBUslim_source_location@impl@1@@Z; PDB internal.
inline void winrt_throw_last_error(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A6A4U)));
    target(self, p0);
}

// RVA 0x8A734; ?unconditional_release_ref@?$com_ptr@U?$weak_ref@$00$00@impl@winrt@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_winrt__impl__weak_ref_1__1____unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A734U)));
    target(self);
}

// RVA 0x8CB50; ??R<lambda_3064d8def775c34a153ac9d1100e8714>@@QEBA@AEBUIDisplayMuxAppPreferenceFactory2@Internal@Display@Devices@Windows@winrt@@@Z; PDB internal.
inline void lambda_3064d8def775c34a153ac9d1100e8714__operator(const void* self, const void* p0) {
    using Fn = void (*)(const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CB50U)));
    target(self, p0);
}

// RVA 0x8CBA8; ??R<lambda_5a9d584c5c1711b0b2473a68e2a5f072>@@QEBA@XZ; PDB internal.
inline void lambda_5a9d584c5c1711b0b2473a68e2a5f072__operator(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CBA8U)));
    target(self);
}

// RVA 0x8D370; ?AddRef@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D370U)));
    return target(self);
}

// RVA 0x8D634; ?CheckOcclusion@CDXGIFactory@@SAJPEAUHWND__@@0PEA_N1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CheckOcclusion(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D634U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8DAC0; ?CloseAdapters@CDXGIFactory@@AEAAXAEAU_D3DKMT_ENUMADAPTERS2@@P6AJPEBU_D3DKMT_CLOSEADAPTER@@@Z@Z; PDB internal.
inline void CDXGIFactory_CloseAdapters(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DAC0U)));
    target(self, p0, p1);
}

// RVA 0x8DB30; ?CreateExclusiveWindowlessSwapChain@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateExclusiveWindowlessSwapChain(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DB30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8DDAC; ?CreateIndirectSwapChainWithLockOwnerImpl@CDXGIFactory@@AEAAJPEAUILockOwner@@AEBUTConstructorArgs@CDXGIIndirectSwapChain@@PEAPEAV4@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateIndirectSwapChainWithLockOwnerImpl(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DDACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x8DF2C; ?CreateOutputFromHandle@CDXGIFactory@@QEAAJPEAUIUnknown@@PEAXPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateOutputFromHandle(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DF2CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x8E170; ?CreateSwapChainDDAFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAXPEAPEAUIDXGISwapChainDWM1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDDAFromHandle(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E170U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x8E200; ?CreateSwapChainDWM@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E200U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8E340; ?CreateSwapChainDWMFromHandle@CDXGIFactory@@UEAAJPEAUIUnknown@@PEAUDXGI_SWAP_CHAIN_DESC1@@PEAUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAXPEAPEAUIDXGISwapChainDWM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainDWMFromHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E340U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8E3D0; ?CreateSwapChainForCoreWindow@CDXGIFactory@@UEAAJPEAUIUnknown@@0PEBUDXGI_SWAP_CHAIN_DESC1@@PEAUIDXGIOutput@@PEAPEAUIDXGISwapChain1@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E3D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x8E600; ?CreateSwapPoolInternal@CDXGIFactory@@UEAAJPEAUIUnknown@@PEBXPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E600U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8E620; ?DumpObject@CDXGIFactory@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E620U)));
    return target(self, p0);
}

// RVA 0x8E900; ?DumpProducer@CDXGIFactory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E900U)));
    return target(self);
}

// RVA 0x8EADC; ?ETWWrite@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_ETWWrite(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EADCU)));
    target(self);
}

// RVA 0x8ECE0; ?EnumWarpAdapter@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ECE0U)));
    return target(self, p0, p1);
}

// RVA 0x8F670; ?GetCompatShimInfo@CDXGIFactory@@UEAAXPEAUDXGI_COMPATSHIM_INFO@@@Z; PDB internal.
inline void CDXGIFactory_GetCompatShimInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F670U)));
    target(self, p0);
}

// RVA 0x8F6D0; ?GetCreationFlags@CDXGIFactory@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F6D0U)));
    return target(self);
}

// RVA 0x8FD10; ?GetDFlipOutput@CDXGISwapChain@@UEAAPEAUIDXGIOutput@@XZ; PDB internal.
[[nodiscard]] inline void* CDXGISwapChain_GetDFlipOutput(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FD10U)));
    return target(self);
}

// RVA 0x8FD30; ?GetDevice@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain__GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FD30U)));
    return target(self, p0, p1);
}

// RVA 0x8FD30; ?GetParent@?QIDXGIIndirectSwapChain@@CDXGIIndirectSwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FD30U)));
    return target(self, p0, p1);
}

// RVA 0x8FED0; ?GetParent@?$CDXGIObjectImpl@VCComMultiThreadModelDxgi@@UIDXGILightweightDevice@@@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_CComMultiThreadModelDxgi__struct_IDXGILightweightDevice__GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FED0U)));
    return target(self, p0, p1);
}

// RVA 0x8FED0; ?GetParent@CDXGIFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FED0U)));
    return target(self, p0, p1);
}

// RVA 0x8FF40; ?GetPrivateData@CDXGIFactory@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8FFE0; ?GetSharedResourceAdapterLuid@CDXGIFactory@@UEAAJPEAXPEAU_LUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FFE0U)));
    return target(self, p0, p1);
}

// RVA 0x90080; ?GetSummaryInfoQueueMessageID@CDXGIFactory@@UEAAXPEAH@Z; PDB internal.
inline void CDXGIFactory_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90080U)));
    target(self, p0);
}

// RVA 0x900A0; ?GetVidPnSourceId@CDXGIFactory@@UEAAIPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGIFactory_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x900A0U)));
    return target(self, p0);
}

// RVA 0x900B0; ?Init@CDXGISurfaceDIBSection@@QEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISurfaceDIBSection_Init(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x900B0U)));
    return target(self, p0, p1);
}

// RVA 0x901CC; ?IsPowerSettingsForcingPowerSavingGpuPreference@CDXGIFactory@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIFactory_IsPowerSettingsForcingPowerSavingGpuPreference() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x901CCU)));
    return target();
}

// RVA 0x90220; ?IsWindowedStereoEnabled@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90220U)));
    return target(self);
}

// RVA 0x90270; ?LOEnter@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90270U)));
    target(self);
}

// RVA 0x90290; ?LOLeave@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90290U)));
    target(self);
}

// RVA 0x902B0; ?LOTryEnter@CDXGIFactory@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x902B0U)));
    return target(self);
}

// RVA 0x902D0; ?LoadEffects@CDXGIFactory@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_LoadEffects(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x902D0U)));
    return target(self, p0);
}

// RVA 0x902DC; ?OnAltEnter@CDXGIFactory@@QEAAXXZ; PDB internal.
inline void CDXGIFactory_OnAltEnter(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x902DCU)));
    target(self);
}

// RVA 0x91110; ?QueryInterface@CLockOwner@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CLockOwner_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91110U)));
    return target(self, p0, p1);
}

// RVA 0x911D0; ?RegistryAppOnHMDChangedCallback@CDXGIFactory@@SAX_NKPEAX@Z; PDB internal.
inline void CDXGIFactory_RegistryAppOnHMDChangedCallback(bool p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(bool, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x911D0U)));
    target(p0, p1, p2);
}

// RVA 0x91930; ?ResetCompatValues@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_ResetCompatValues(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91930U)));
    target(self);
}

// RVA 0x91980; ?SetPrivateData@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91980U)));
    return target(self, p0, p1, p2);
}

// RVA 0x919E4; ?SetPrivateDataHelper@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@IEAAJAEBU_GUID@@IPEBXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__SetPrivateDataHelper(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x919E4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x91C00; ?SetPrivateDataInterface@?$CDXGIObjectImpl@VCComMultiThreadModelNoCS@ATL@@UIDXGIAdapter4@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIObjectImpl_class_ATL__CComMultiThreadModelNoCS__struct_IDXGIAdapter4__SetP_4dbb826914651c27(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91C00U)));
    return target(self, p0, p1);
}

// RVA 0x91C30; ?SetPrivateDataInterface@?$CDXGIUseCountedObjectImpl@UILockOwner@@UIDXGIIndirectSwapChain@@@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIUseCountedObjectImpl_struct_ILockOwner__struct_IDXGIIndirectSwapChain__Set_693474253f7df377(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91C30U)));
    return target(self, p0, p1);
}

// RVA 0x91C60; ?SetPrivateDataInterface@CDXGIFactory@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91C60U)));
    return target(self, p0, p1);
}

// RVA 0x91CD4; ?Signal12@EffectsInfo@CDXGISwapChain@@QEAAXPEAUID3D12CommandQueue@@@Z; PDB internal.
inline void EffectsInfo_Signal12(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91CD4U)));
    target(self, p0);
}

// RVA 0x91FB4; ?TryApplyPreference@?$consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference@UIDisplayMuxAppPreference@Internal@Display@Devices@Windows@winrt@@@impl@winrt@@QEBA@XZ; PDB internal.
inline void consume_Windows_Devices_Display_Internal_IDisplayMuxAppPreference_struct_winrt__a28cf32faf704ee3(const void* self) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x91FB4U)));
    target(self);
}

// RVA 0x92000; ?UCReleaseUse@?$CMTUseCountedObject@VCDXGIIndirectSwapChain@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CMTUseCountedObject_class_CDXGIIndirectSwapChain__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92000U)));
    return target(self);
}

// RVA 0x924F0; ?_GetEntries@?$CDXGIUseCountedDeviceSubObjectImpl@UIDXGIIndirectSwapChain@@@@SAPEBU_ATL_INTMAP_ENTRY@ATL@@XZ; PDB internal.
[[nodiscard]] inline const void* CDXGIUseCountedDeviceSubObjectImpl_struct_IDXGIIndirectSwapChain___GetEntries() {
    using Fn = const void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x924F0U)));
    return target();
}

// RVA 0x92E04; ?unconditional_release_ref@?$com_ptr@UIApartmentShutdown@@@winrt@@AEAAXXZ; PDB internal.
inline void com_ptr_struct_IApartmentShutdown__unconditional_release_ref(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92E04U)));
    target(self);
}

// RVA 0x92F40; ??$?RAEAUansistring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUansistring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92F40U)));
    return target(self, p0);
}

// RVA 0x92FA0; ??$?RAEAUstring_tag@tson@@@output_archive@tson@@QEAAAEAV01@AEAUstring_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__string_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92FA0U)));
    return target(self, p0);
}

// RVA 0x93000; ??$?RUsize_tag@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAUsize_tag@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___struct_tson__size_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93000U)));
    return target(self, p0);
}

// RVA 0x9304C; ??$?RV?$nvp@AEAD@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAD@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9304CU)));
    return target(self, p0);
}

// RVA 0x930D8; ??$?RV?$nvp@AEAE@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAE@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_unsigned_char(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x930D8U)));
    return target(self, p0);
}

// RVA 0x9312C; ??$?RV?$nvp@AEAN@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@AEAN@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_double(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9312CU)));
    return target(self, p0);
}

// RVA 0x93210; ??$?RV?$nvp@Uansistring_tag@tson@@@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@Uansistring_tag@tson@@@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_struct_tson__ansistring_tag(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93210U)));
    return target(self, p0);
}

// RVA 0x93240; ??$?RV?$nvp@_N@tson@@@output_archive@tson@@QEAAAEAV01@$$QEAV?$nvp@_N@1@@Z; PDB internal.
[[nodiscard]] inline void* output_archive_operator___class_tson__nvp_bool(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93240U)));
    return target(self, p0);
}

// RVA 0x93554; ??$process@V?$nvp@AEAG@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAG@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_unsigned_short(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93554U)));
    target(self, p0);
}

// RVA 0x935B0; ??$process@V?$nvp@AEAJ@tson@@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAJ@1@@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_long(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x935B0U)));
    target(self, p0);
}

// RVA 0x93608; ??$process@V?$nvp@AEAUansistring_tag@tson@@@tson@@V?$nvp@AEAI@2@V?$nvp@AEAUstring_tag@tson@@@2@V12@@output_archive@tson@@AEAAX$$QEAV?$nvp@AEAUansistring_tag@tson@@@1@$$QEAV?$nvp@AEAI@1@$$QEAV?$nvp@AEAUstring_tag@tson@@@1@0@Z; PDB internal.
inline void output_archive_process_class_tson__nvp_struct_tson__ansistring_tag_____class_ts_1ee86250abd8b594(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = void (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x93608U)));
    target(self, p0, p1, p2, p3);
}

// RVA 0x937C8; ??$push_back@E@write_buffer@tson@@QEAA_NAEBE@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_unsigned_char(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x937C8U)));
    return target(self, p0);
}

// RVA 0x937C8; ??$push_back@W4archive_marker@details@tson@@@write_buffer@tson@@QEAA_NAEBW4archive_marker@details@1@@Z; PDB internal.
[[nodiscard]] inline bool write_buffer_push_back_enum_tson__details__archive_marker(void* self, const void* p0) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x937C8U)));
    return target(self, p0);
}

// RVA 0x9424C; ?AddAppCompatHighDPIAwareRegKey@@YAXXZ; PDB internal.
inline void global_AddAppCompatHighDPIAwareRegKey() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9424CU)));
    target();
}

// RVA 0x942A0; ?AddUseBuffer@CDXGISwapChain@@KAXPEAUIUnknown@@@Z; PDB internal.
inline void CDXGISwapChain_AddUseBuffer(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x942A0U)));
    target(p0);
}

// RVA 0x94330; ?CheckMultiplaneOverlaySupport@CD3D12Device@@UEAAJPEAUIDXGIResource@@IPEBUDXGI_CHECK_MULTIPLANEOVERLAYSUPPORT_PLANE_INFO@@PEAH2PEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94330U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x9434C; ?CreateEffectsD3D12DeviceAndQueue@CDXGISwapChain@@AEAAJAEAUEffectsInfo@1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateEffectsD3D12DeviceAndQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9434CU)));
    return target(self, p0);
}

// RVA 0x9499C; ?CreateFocusProxyWindow@CDXGISwapChain@@QEAAXAEBUtagRECT@@@Z; PDB internal.
inline void CDXGISwapChain_CreateFocusProxyWindow(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9499CU)));
    target(self, p0);
}

// RVA 0x94AA4; ?CreateFullscreenProxy@CDXGISwapChain@@IEAAXPEBI@Z; PDB internal.
inline void CDXGISwapChain_CreateFullscreenProxy(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94AA4U)));
    target(self, p0);
}

// RVA 0x94C00; ?CreateHybridFSSurfaces@CDXGISwapChain@@AEAAJIIAEAUBACK_BUFFER_DESC@@AEAVCDDI_PRIMARY_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateHybridFSSurfaces(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x94C00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x95018; ?CreateSurfaceInternalExtended@CDXGISwapChain@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@_N6@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9, bool p10, bool p11) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*, bool, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95018U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11);
}

// RVA 0x9516C; ?DisableEffects@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_DisableEffects(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9516CU)));
    target(self);
}

// RVA 0x95370; ?EmulateXBOXBehavior@CDXGISwapChain@@UEAAXH@Z; PDB internal.
inline void CDXGISwapChain_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95370U)));
    target(self, p0);
}

// RVA 0x95384; ?EnsureInternalQueue@EffectsInfo@CDXGISwapChain@@QEAAJPEAVCD3D12Device@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t EffectsInfo_EnsureInternalQueue(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95384U)));
    return target(self, p0);
}

// RVA 0x95558; ?ExecuteEffect@?$CFlipPresentToDWM@UCDXGISwapChainWrapper@@@@QEAAPEAUIDXGIResource@@PEAU2@0@Z; PDB internal.
[[nodiscard]] inline void* CFlipPresentToDWM_struct_CDXGISwapChainWrapper__ExecuteEffect(void* self, void* p0, void* p1) {
    using Fn = void* (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95558U)));
    return target(self, p0, p1);
}

// RVA 0x9561C; ?FLOAT_to_SRGB@@YAMM@Z; PDB internal.
[[nodiscard]] inline float global_FLOAT_to_SRGB(float p0) {
    using Fn = float (*)(float);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9561CU)));
    return target(p0);
}

// RVA 0x95660; ?GetBackgroundColor@CDXGISwapChain@@UEAAJPEAU_D3DCOLORVALUE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95660U)));
    return target(self, p0);
}

// RVA 0x956E0; ?GetBufferLayoutInfoTest@CDXGISwapChain@@UEAAXPEAUDXGI_BUFFER_LAYOUT_INFO_TEST@@@Z; PDB internal.
inline void CDXGISwapChain_GetBufferLayoutInfoTest(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x956E0U)));
    target(self, p0);
}

// RVA 0x95C80; ?GetCoreWindow@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95C80U)));
    return target(self, p0, p1);
}

// RVA 0x95FF0; ?GetFrameStatisticsPartner@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_PARTNER@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x95FF0U)));
    return target(self, p0);
}

// RVA 0x96030; ?GetFrameStatisticsTest@CDXGISwapChain@@UEAAJPEAUDXGI_FRAME_STATISTICS_TEST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96030U)));
    return target(self, p0);
}

// RVA 0x96070; ?GetHardwareProtectionCaps@CD3D12Device@@UEAAXPEAH0@Z; PDB internal.
inline void CD3D12Device_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96070U)));
    target(self, p0, p1);
}

// RVA 0x96080; ?GetMatrixTransform@CDXGISwapChain@@UEAAJPEAUDXGI_MATRIX_3X2_F@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96080U)));
    return target(self, p0);
}

// RVA 0x96200; ?GetMonitorRect@CDXGISwapChain@@IEBAHPEAUHWND__@@PEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetMonitorRect(const void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96200U)));
    return target(self, p0, p1);
}

// RVA 0x96340; ?GetMultiplaneOverlayPriority@CDXGISwapChain@@IEAAXPEAH0@Z; PDB internal.
inline void CDXGISwapChain_GetMultiplaneOverlayPriority(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96340U)));
    target(self, p0, p1);
}

// RVA 0x963E0; ?GetParent@CDXGISwapChain@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x963E0U)));
    return target(self, p0, p1);
}

// RVA 0x96400; ?GetPresentationEffectsInfo@CDXGISwapChain@@UEAAXPEAUDXGI_PRESENT_EFFECTS_INFO@@@Z; PDB internal.
inline void CDXGISwapChain_GetPresentationEffectsInfo(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96400U)));
    target(self, p0);
}

// RVA 0x964A0; ?GetRestrictToOutput@CDXGISwapChain@@UEAAJPEAPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x964A0U)));
    return target(self, p0);
}

// RVA 0x964E0; ?GetRotation@CDXGISwapChain@@UEAAJPEAW4DXGI_MODE_ROTATION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x964E0U)));
    return target(self, p0);
}

// RVA 0x965B0; ?GetSourceRect@CDXGISwapChain@@UEAAJPEAUtagRECT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x965B0U)));
    return target(self, p0);
}

// RVA 0x96670; ?GetSourceSize@CDXGISwapChain@@UEAAJPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96670U)));
    return target(self, p0, p1);
}

// RVA 0x96870; ?HasProxyFrontBufferSurface@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96870U)));
    return target(self);
}

// RVA 0x96884; ?InternalUCQueryInterface@@YAJPEAXPEBU_ATL_INTMAP_ENTRY@ATL@@KAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InternalUCQueryInterface(void* p0, const void* p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96884U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x96980; ?IsIndirectUsingPrimaries@CDXGISwapChain@@AEAA_NPEAUIDXGIOutput@@@Z; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_IsIndirectUsingPrimaries(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96980U)));
    return target(self, p0);
}

// RVA 0x96A40; ?IsPassthrough@EffectsInfo@CDXGISwapChain@@QEBA_NXZ; PDB internal.
[[nodiscard]] inline bool EffectsInfo_IsPassthrough(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96A40U)));
    return target(self);
}

// RVA 0x96A80; ?IsTemporaryMonoSupported@CDXGISwapChain@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96A80U)));
    return target(self);
}

// RVA 0x96BDC; ?OnSettingsChanged@CDXGISwapChain@@QEAAXPEAUDX_DATABASE_SETTING_CHANGE_PAYLOAD@@_N@Z; PDB internal.
inline void CDXGISwapChain_OnSettingsChanged(void* self, void* p0, bool p1) {
    using Fn = void (*)(void*, void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96BDCU)));
    target(self, p0, p1);
}

// RVA 0x96EE0; ?OpenResourceFor11On12@CDXGISwapChain@@AEAAJPEAUIDXGIResource@@AEAU?$unique_usecntptr@UIDXGIResource@@@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_OpenResourceFor11On12(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x96EE0U)));
    return target(self, p0, p1);
}

// RVA 0x97020; ?PowerNotificationCallback@CDXGISwapChain@@CAKPEAXK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CDXGISwapChain_PowerNotificationCallback(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97020U)));
    return target(p0, p1, p2);
}

// RVA 0x970C0; ?QueryInterface@CPublicUseCountWatcher@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x970C0U)));
    return target(self, p0, p1);
}

// RVA 0x970DC; ?ReCreateSwapchainBufferForProtection@CDXGISwapChain@@IEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_ReCreateSwapchainBufferForProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x970DCU)));
    return target(self, p0);
}

// RVA 0x9732C; ?RegisterPowerNotificationCallback@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_RegisterPowerNotificationCallback(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9732CU)));
    target(self);
}

// RVA 0x97500; ?Release@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@AEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___30f933aee1d8adac(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97500U)));
    return target(self);
}

// RVA 0x97D80; ?ResolveSharedResource@CD3D12Device@@UEAAXPEAUIDXGIResource@@@Z; PDB internal.
inline void CD3D12Device_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97D80U)));
    target(self, p0);
}

// RVA 0x97D90; ?RestoreDesktopMode@CPrepWin32Sentinel@CDXGISwapChain@@AEAAXPEAVCDXGIOutput@@@Z; PDB internal.
inline void CPrepWin32Sentinel_RestoreDesktopMode(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97D90U)));
    target(self, p0);
}

// RVA 0x97E94; ?SetEffectsPassthrough@CDXGISwapChain@@AEAAX_N@Z; PDB internal.
inline void CDXGISwapChain_SetEffectsPassthrough(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97E94U)));
    target(self, p0);
}

// RVA 0x97F30; ?SetLayoutSyncObject@CDXGISwapChain@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetLayoutSyncObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x97F30U)));
    return target(self, p0);
}

// RVA 0x98020; ?SetSourceSize@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98020U)));
    return target(self, p0, p1);
}

// RVA 0x98168; ?ShouldTerminateOnIndirectStall@CDXGISwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGISwapChain_ShouldTerminateOnIndirectStall(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98168U)));
    return target(self);
}

// RVA 0x9821C; ?ShowNotification@CDXGISwapChain@@AEAAXK@Z; PDB internal.
inline void CDXGISwapChain_ShowNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9821CU)));
    target(self, p0);
}

// RVA 0x98228; ?SupportsDeferredWait@EffectsInfo@CDXGISwapChain@@QEAA_NXZ; PDB internal.
[[nodiscard]] inline bool EffectsInfo_SupportsDeferredWait(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98228U)));
    return target(self);
}

// RVA 0x98240; ?UCBreakCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98240U)));
    target(self);
}

// RVA 0x98260; ?UCEstablishCyclicReferences@CPublicUseCountWatcher@@UEAAXXZ; PDB internal.
inline void CPublicUseCountWatcher_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98260U)));
    target(self);
}

// RVA 0x98280; ?UCQueryInterface@CDXGISwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98280U)));
    return target(self, p0, p1, p2);
}

// RVA 0x982B0; ?UCQueryInterface@CPublicUseCountWatcher@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x982B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x982D4; ?UnregisterSettingsChangedCallbacks@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UnregisterSettingsChangedCallbacks(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x982D4U)));
    target(self);
}

// RVA 0x983D4; ?UpdateAppStatus@CDXGISwapChain@@AEAAXXZ; PDB internal.
inline void CDXGISwapChain_UpdateAppStatus(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x983D4U)));
    target(self);
}

// RVA 0x98568; ?UpdateEmulatedFrameStatistics@CDXGISwapChain@@QEAAJPEAUDXGI_FRAME_STATISTICS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_UpdateEmulatedFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98568U)));
    return target(self, p0);
}

// RVA 0x987B0; ?advance@read_buffer@tson@@QEAAPEAEXZ; PDB internal.
[[nodiscard]] inline void* read_buffer_advance(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x987B0U)));
    return target(self);
}

// RVA 0x98804; ?clear@?$vector_nothrow@Utest_flag@tip2@@@tip2@@QEAAXXZ; PDB internal.
inline void vector_nothrow_struct_tip2__test_flag__clear(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98804U)));
    target(self);
}

// RVA 0x98AC0; ?deserialize@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXAEAVinput_archive@tson@@@Z; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___866ae4adfac5016a(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98AC0U)));
    target(self, p0);
}

// RVA 0x98B3C; ?end_update@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__end_update(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98B3CU)));
    target(self);
}

// RVA 0x98CE0; ?evaluate@?$merged_data@U_tip_DxgiEffectsTipTest@DxgiTipTests@@U12@@details@tip2@@EEAAXXZ; PDB internal.
inline void merged_data_struct_DxgiTipTests___tip_DxgiEffectsTipTest__struct_DxgiTipTests___dcb62e8091e7a718(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98CE0U)));
    target(self);
}

// RVA 0x98CF4; ?evaluate@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXXZ; PDB internal.
inline void shared_data_0__0__0__evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98CF4U)));
    target(self);
}

// RVA 0x98D60; ?evaluate@_tip_DxgiEffectsTipTest@DxgiTipTests@@QEAAXXZ; PDB internal.
inline void tip_DxgiEffectsTipTest_evaluate(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x98D60U)));
    target(self);
}

// RVA 0x990F4; ?evaluate_flags@details@tip2@@YA_NAEBVtest_state@2@PEBUtest_requirement@2@11@Z; PDB internal.
[[nodiscard]] inline bool details_evaluate_flags(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = bool (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x990F4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x991BC; ?find_flags_match@details@tip2@@YAPEBUtest_requirement@2@AEBVtest_state@2@PEBU32@_N@Z; PDB internal.
[[nodiscard]] inline const void* details_find_flags_match(void* self, const void* p0, const void* p1, bool p2) {
    using Fn = const void* (*)(void*, const void*, const void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x991BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x99210; ?finish@output_archive@tson@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t output_archive_finish(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99210U)));
    return target(self);
}

// RVA 0x99284; ?finishNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_finishNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99284U)));
    target(self);
}

// RVA 0x99404; ?on_result@?$shared_data@$0A@$0A@$0A@@details@tip2@@AEAAXAEAUTipReportingInfo@@@Z; PDB internal.
inline void shared_data_0__0__0__on_result(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99404U)));
    target(self, p0);
}

// RVA 0x994D8; ?push_node@input_archive@tson@@AEAAXXZ; PDB internal.
inline void input_archive_push_node(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x994D8U)));
    target(self);
}

// RVA 0x99550; ?reason_string@details@tip2@@YAPEBDPEBD@Z; PDB internal.
[[nodiscard]] inline const void* details_reason_string(void* self, const void* p0) {
    using Fn = const void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99550U)));
    return target(self, p0);
}

// RVA 0x996AC; ?reset@?$unique_usecntptr@UID3D11DeviceContext5@@@@QEAAXPEAUID3D11DeviceContext5@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11DeviceContext5__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x996ACU)));
    target(self, p0);
}

// RVA 0x996AC; ?reset@?$unique_usecntptr@UID3D11Fence@@@@QEAAXPEAUID3D11Fence@@@Z; PDB internal.
inline void unique_usecntptr_struct_ID3D11Fence__reset(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x996ACU)));
    target(self, p0);
}

// RVA 0x99724; ?save_nothrow@tson@@YAXAEAVoutput_archive@1@AEAUtest_flag@tip2@@@Z; PDB internal.
inline void tson_save_nothrow(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99724U)));
    target(self, p0, p1);
}

// RVA 0x99C24; ?search@input_archive@tson@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool input_archive_search(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x99C24U)));
    return target(self);
}

// RVA 0x9A17C; ?startNode@output_archive@tson@@QEAAXXZ; PDB internal.
inline void output_archive_startNode(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A17CU)));
    target(self);
}

// RVA 0x9A1B8; ?top@?$stack@W4node_type@output_archive@tson@@@details@tson@@QEAAAEAW4node_type@output_archive@3@XZ; PDB internal.
[[nodiscard]] inline void* stack_enum_tson__output_archive__node_type__top(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A1B8U)));
    return target(self);
}

// RVA 0x9A230; ?write_name@output_archive@tson@@AEAA_N_N@Z; PDB internal.
[[nodiscard]] inline bool output_archive_write_name(void* self, bool p0) {
    using Fn = bool (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A230U)));
    return target(self, p0);
}

// RVA 0x9A870; ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainApplicationClass_ApplySwapChainCreationStateFullScreen(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A870U)));
    return target(self, p0);
}

// RVA 0x9AA20; ?GetCompositionSurface@CDXGISwapChain@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA20U)));
    return target(self, p0);
}

// RVA 0x9AA50; ?GetCompositionSurface@CDXGISwapChainDWMLegacy@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA50U)));
    return target(self, p0);
}

// RVA 0x9AA70; ?GetLogicalSurfaceHandle@CDXGISwapChainDWMLegacy@@UEAAJPEA_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA70U)));
    return target(self, p0);
}

// RVA 0x9AA90; ?GetParent@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA90U)));
    return target(self, p0, p1);
}

// RVA 0x9AAB0; ?GetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AAB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9AAD0; ?Present@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AAD0U)));
    return target(self, p0, p1);
}

// RVA 0x9AB00; ?ResizeTarget@CDXGISwapChainDWMLegacy@@UEAAJPEBUDXGI_MODE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AB00U)));
    return target(self, p0);
}

// RVA 0x9AB20; ?SetFrontBufferRenderingMode@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetFrontBufferRenderingMode(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AB20U)));
    return target(self, p0);
}

// RVA 0x9AB40; ?SetHardwareProtection@CDXGISwapChain@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AB40U)));
    return target(self, p0);
}

// RVA 0x9AC20; ?SetHardwareProtection@CDXGISwapChainDWMLegacy@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC20U)));
    return target(self, p0);
}

// RVA 0x9AC80; ?SetPlaneFlipAwaySignals@CDXGISwapChain@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AC80U)));
    return target(self, p0, p1);
}

// RVA 0x9ADD0; ?SetPlaneFlipAwaySignals@CDXGISwapChainDWMLegacy@@UEAAJIPEBU_DXGI_PRESENT_PLANE_FLIP_AWAY_SIGNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPlaneFlipAwaySignals(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ADD0U)));
    return target(self, p0, p1);
}

// RVA 0x9ADF0; ?SetPrivateData@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9ADF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9AE10; ?SetPrivateDataInterface@CDXGISwapChainDWMLegacy@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AE10U)));
    return target(self, p0, p1);
}

// RVA 0x9AE50; ?SwapBuffers@CDXGISwapChain@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChain_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AE50U)));
    return target(self, p0, p1);
}

// RVA 0x9AF40; ?SwapBuffers@CDXGISwapChainDWMLegacy@@UEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGISwapChainDWMLegacy_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AF40U)));
    return target(self, p0, p1);
}

// RVA 0x9B068; ?Init@VideoMemoryBudgetModuleData@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t VideoMemoryBudgetModuleData_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B068U)));
    return target(self);
}

// RVA 0x9B138; ?IsStereoEnabledInternal@StereoModuleData@@SA_NXZ; PDB internal.
[[nodiscard]] inline bool StereoModuleData_IsStereoEnabledInternal() {
    using Fn = bool (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B138U)));
    return target();
}

// RVA 0x9B190; ?RegisterOcclusionStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9B250; ?RegisterStereoStatusEvent@CDXGIFactory@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B250U)));
    return target(self, p0, p1);
}

// RVA 0x9B2E0; ?RegisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXPEAX0@Z; PDB internal.
inline void CDXGIFactory_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B2E0U)));
    target(self, p0, p1);
}

// RVA 0x9B350; ?RegisterStereoStatusWindow@CDXGIFactory@@UEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIFactory_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B350U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9B3F0; ?RegisterVideoMemoryBudgetChangeNotificationEvent@CDXGIAdapter@@UEAAJPEAXPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIAdapter_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B3F0U)));
    return target(self, p0, p1);
}

// RVA 0x9B55C; ?RegisterWindowMessageA@NotificationRegistry@@QEAAJPEAUHWND__@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NotificationRegistry_RegisterWindowMessageA(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B55CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x9B5B0; ?SetStereoEnabled@CDXGIFactory@@UEAAXH@Z; PDB internal.
inline void CDXGIFactory_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B5B0U)));
    target(self, p0);
}

// RVA 0x9B7A0; ?UnregisterHardwareContentProtectionTeardownStatus@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B7A0U)));
    target(self, p0);
}

// RVA 0x9B820; ?UnregisterStereoStatus@CDXGIFactory@@UEAAXK@Z; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B820U)));
    target(self, p0);
}

// RVA 0x9B880; ?UnregisterStereoStatusWinRTDisplayPropertiesCB@CDXGIFactory@@UEAAXXZ; PDB internal.
inline void CDXGIFactory_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B880U)));
    target(self);
}

// RVA 0x9B8C0; ?UnregisterVideoMemoryBudgetChangeNotification@CDXGIAdapter@@UEAAXK@Z; PDB internal.
inline void CDXGIAdapter_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9B8C0U)));
    target(self, p0);
}

// RVA 0x9C6F0; ?Abandon@CDXGIIndirectSwapChain@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_Abandon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C6F0U)));
    return target(self);
}

// RVA 0x9C730; ?AcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K3@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AcquireBuffer12(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C730U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9C850; ?AddBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C850U)));
    return target(self, p0);
}

// RVA 0x9C9E0; ?AddBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_AddBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9C9E0U)));
    return target(self, p0);
}

// RVA 0x9CBA8; ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAXPEAPEAUID3D12Resource@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_Create(void* self, const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = void (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CBA8U)));
    target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9D1A0; ?CreateInstance@?$CComObject@VCDXGILightweightDevice@@@ATL@@SAJPEAPEAV12@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__CreateInstance(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D1A0U)));
    return target(p0);
}

// RVA 0x9D48C; ?DoesDeviceSupportWddm2@CDXGIIndirectSwapChain@@AEAA_NXZ; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_DoesDeviceSupportWddm2(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D48CU)));
    return target(self);
}

// RVA 0x9D4F4; ?FindTableSlot12@CDXGIIndirectSwapChain@@AEAA_NPEAUID3D12Resource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot12(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D4F4U)));
    return target(self, p0, p1);
}

// RVA 0x9D538; ?FindTableSlot@CDXGIIndirectSwapChain@@AEAA_NPEAUIDXGIResource@@PEAI@Z; PDB internal.
[[nodiscard]] inline bool CDXGIIndirectSwapChain_FindTableSlot(void* self, void* p0, void* p1) {
    using Fn = bool (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D538U)));
    return target(self, p0, p1);
}

// RVA 0x9D7B0; ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CDXGILightweightDevice_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D7B0U)));
    return target(self);
}

// RVA 0x9D860; ?GetHandle@CDXGIIndirectSwapChain@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CDXGIIndirectSwapChain_GetHandle(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D860U)));
    return target(self);
}

// RVA 0x9D86C; ?ProcessAcquire@CDXGIIndirectSwapChain@@AEAAJPEAU_D3DKMT_ACQUIRESWAPCHAIN@@PEAIPEAPEAUIDXGIResource@@PEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K5@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ProcessAcquire(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D86CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9DCC0; ?QueryInterface@?$CComObject@VCDXGILightweightDevice@@@ATL@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CComObject_class_CDXGILightweightDevice__QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DCC0U)));
    return target(self, p0, p1);
}

// RVA 0x9DD00; ?ReleaseAndAcquireBuffer12@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUID3D12Resource@@PEAPEAUID3D12Fence@@PEA_K4@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_ReleaseAndAcquireBuffer12(void* self, std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DD00U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x9DED0; ?ReleaseFromSwapChain@CDXGILightweightDevice@@UEAAXXZ; PDB internal.
inline void CDXGILightweightDevice_ReleaseFromSwapChain(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DED0U)));
    target(self);
}

// RVA 0x9DF70; ?RemoveBuffer12@CDXGIIndirectSwapChain@@UEAAJPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer12(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DF70U)));
    return target(self, p0);
}

// RVA 0x9E060; ?RemoveBuffer@CDXGIIndirectSwapChain@@UEAAJPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_RemoveBuffer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E060U)));
    return target(self, p0);
}

// RVA 0x9E1E0; ?SetForOutput@CDXGIIndirectSwapChain@@UEAAJIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_SetForOutput_2(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E1E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9E250; ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@UEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z; PDB internal.
inline void CDXGIIndirectSwapChain_StopIndirectDisplaySession(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E250U)));
    target(self, p0, p1);
}

// RVA 0x9E2C0; ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDXGIIndirectSwapChain_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E2C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9EA44; ?LogCompatShimModeChangeInfo@CDXGITelemetryHelper@@QEAAXAEBUCompatShimModeChangeInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatShimModeChangeInfo(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EA44U)));
    target(self, p0);
}

// RVA 0x9EBA4; ?LogCompatString@CDXGITelemetryHelper@@QEAAXPEBD@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCompatString(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EBA4U)));
    target(self, p0);
}

// RVA 0x9EC48; ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAPEAUIDXGISwapChainDWM@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainDWMEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC48U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9EC84; ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEAVCDXGIAdapter@@PEAUIUnknown@@PEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z; PDB internal.
inline void CDXGITelemetryHelper_LogCreateSwapChainForCoreWindowEvent(void* self, void* p0, void* p1, const void* p2, void* p3, std::int32_t p4) {
    using Fn = void (*)(void*, void*, void*, const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9EC84U)));
    target(self, p0, p1, p2, p3, p4);
}

// RVA 0x9F2FC; ?LogFullscreenPresentInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUFullscreenPresentInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogFullscreenPresentInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F2FCU)));
    target(self, p0, p1);
}

// RVA 0x9F76C; ?LogHybridScanOutInfo@CDXGITelemetryHelper@@QEAAXAEBU_LUID@@AEBUHybridScanOutTelemetryInfo@@@Z; PDB internal.
inline void CDXGITelemetryHelper_LogHybridScanOutInfo(void* self, const void* p0, const void* p1) {
    using Fn = void (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F76CU)));
    target(self, p0, p1);
}

// RVA 0x9F8C4; ?LogTakeOwnershipCall@CDXGITelemetryHelper@@QEAAXXZ; PDB internal.
inline void CDXGITelemetryHelper_LogTakeOwnershipCall(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F8C4U)));
    target(self);
}

// RVA 0xA0690; ?CheckDirectFlipSupport@CD3D12Device@@UEAAJIPEAUIDXGIResource@@0PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0690U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA06C0; ?CheckPresentDurationSupport@CD3D12Device@@UEAAJIIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA06C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA0828; ?CreateInstance@?$CUseCountedObject@VCD3D12Fence@@@@SAXAEBUTConstructorArgs@CD3D12Fence@@PEAUILockOwner@@PEAX2AEBU_GUID@@PEAPEAX@Z; PDB internal.
inline void CUseCountedObject_class_CD3D12Fence__CreateInstance(const void* p0, void* p1, void* p2, void* p3, const void* p4, void* p5) {
    using Fn = void (*)(const void*, void*, void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA0828U)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA08C0; ?CreateSurfaceInternal@CD3D12Device@@UEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEAXPEBUDXGI_SURFACE_DESC@@IIII2PEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA08C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA091C; ?CreateSurfaceInternalExtended@CD3D12Device@@QEAAJPEAUIDXGISwapChainInternal@@PEAUIUseCounted2@@PEBUDXGI_SURFACE_DESC@@IIIIPEAXPEBIPEAPEAUIDXGIResource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_CreateSurfaceInternalExtended(void* self, void* p0, void* p1, const void* p2, std::uint32_t p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7, const void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA091CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0xA1110; ?Flush@CD3D12Device@@UEAAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1110U)));
    return target(self, p0);
}

// RVA 0xA1150; ?GetDesc@CD3D12Device@@UEAAJPEAUIDXGIResource@@PEAUDXGI_SURFACE_DESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1150U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA11E0; ?GetEvictionPriority@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetEvictionPriority(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA11E0U)));
    return target(self, p0);
}

// RVA 0xA11E0; ?GetUsage@CD3D12Resource@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetUsage(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA11E0U)));
    return target(self, p0);
}

// RVA 0xA11F0; ?GetGammaCaps@CD3D12Device@@UEAAJPEAUDXGI_GAMMA_CONTROL_CAPABILITIES@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA11F0U)));
    return target(self, p0);
}

// RVA 0xA1230; ?GetMultiplaneOverlayCaps@CD3D12Device@@UEAAJIPEAUDXGI_MULTIPLANE_OVERLAY_CAPS@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1230U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA1270; ?GetMultiplaneOverlayGroupCaps@CD3D12Device@@UEAAJIIPEAUDXGI_INTERNAL_MULTIPLANE_OVERLAY_GROUP_CAPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1270U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA12B0; ?GetSharedHandle@CD3D12Resource@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA12B0U)));
    return target(self, p0);
}

// RVA 0xA12D0; ?GetSwapChainObject@CD3D12Device@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_GetSwapChainObject(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA12D0U)));
    return target(self, p0, p1);
}

// RVA 0xA12F0; ?IsXBOX@CD3D12Device@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA12F0U)));
    return target(self);
}

// RVA 0xA1370; ?OpenFence@CD3D12Device@@UEAAJPEAXPEAPEAUIDXGIFenceInternal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1370U)));
    return target(self, p0, p1);
}

// RVA 0xA13F8; ?OpenSharedResource1Extended@CD3D12Device@@QEAAJPEAXIAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource1Extended(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA13F8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA1550; ?OpenSharedResource@CD3D12Device@@UEAAJPEAXHAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1550U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA15F0; ?Present@CD3D12Device@@UEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA15F0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA163C; ?PresentExtended@CD3D12Device@@QEAAJPEBUDXGI_PRESENTSURFACE@@IPEAUIDXGIResource@@PEAXIIIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Device_PresentExtended(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, void* p7) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA163CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0xA1C00; ?QueryInterface@SwapChainAssistant@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t SwapChainAssistant_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1C00U)));
    return target(self, p0, p1);
}

// RVA 0xA1CD0; ?RemoveDevice@CD3D12Device@@UEAAXJ@Z; PDB internal.
inline void CD3D12Device_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1CD0U)));
    target(self, p0);
}

// RVA 0xA1D10; ?UCAddUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1D10U)));
    return target(self);
}

// RVA 0xA1D30; ?UCAddUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1D30U)));
    return target(self);
}

// RVA 0xA1D40; ?UCReleaseUse@?$CDelegatingUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDelegatingUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1D40U)));
    return target(self);
}

// RVA 0xA1D60; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Fence@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Fence__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1D60U)));
    return target(self);
}

// RVA 0xA1DA0; ?UCReleaseUse@?$CUseCountedObject@VCD3D12Resource@@@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CUseCountedObject_class_CD3D12Resource__UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1DA0U)));
    return target(self);
}

// RVA 0xA1DE0; ?CreateSharedHandle@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1DE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA1E30; ?CreateSharedHandleInternal@CD3D12Resource@@UEAAJPEBU_SECURITY_ATTRIBUTES@@KPEBGPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_CreateSharedHandleInternal(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1E30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xA1E60; ?GetDesc@CD3D12Resource@@UEAAJPEAUDXGI_SURFACE_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1E60U)));
    return target(self, p0);
}

// RVA 0xA1EC0; ?GetDevice@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1EC0U)));
    return target(self, p0, p1);
}

// RVA 0xA1EE0; ?GetParent@CD3D12Resource@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1EE0U)));
    return target(self, p0, p1);
}

// RVA 0xA1F10; ?GetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@PEAIPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1F10U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA1FB0; ?SetPrivateData@CD3D12Resource@@UEAAJAEBU_GUID@@IPEBX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA1FB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xA2030; ?SetPrivateDataInterface@CD3D12Resource@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CD3D12Resource_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2030U)));
    return target(self, p0, p1);
}

// RVA 0xA2960; ?AttachHelper@@YAJPEBD0PEAPEAXPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_AttachHelper(const void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2960U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA29FC; ?DetachHelper@@YAXPEBDPEAPEAXPEAX@Z; PDB internal.
inline void global_DetachHelper(const void* p0, void* p1, void* p2) {
    using Fn = void (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA29FCU)));
    target(p0, p1, p2);
}

// RVA 0xA2A40; ?My_EnumDisplaySettingsA@@YAHPEBDKPEAU_devicemodeA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsA(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2A40U)));
    return target(p0, p1, p2);
}

// RVA 0xA2A60; ?My_EnumDisplaySettingsExA@@YAHPEBDKPEAU_devicemodeA@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExA(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2A60U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA2CF0; ?My_EnumDisplaySettingsExW@@YAHPEBGKPEAU_devicemodeW@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsExW(const void* p0, std::uint32_t p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2CF0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA2F90; ?My_EnumDisplaySettingsW@@YAHPEBGKPEAU_devicemodeW@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_EnumDisplaySettingsW(const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2F90U)));
    return target(p0, p1, p2);
}

// RVA 0xA2FB0; ?My_GetDC@@YAPEAUHDC__@@PEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline void* global_My_GetDC(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA2FB0U)));
    return target(p0);
}

// RVA 0xA3000; ?My_QueryDisplayConfig@@YAJIPEAIPEAUDISPLAYCONFIG_PATH_INFO@@0PEAUDISPLAYCONFIG_MODE_INFO@@PEAW4DISPLAYCONFIG_TOPOLOGY_ID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_My_QueryDisplayConfig(std::uint32_t p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3000U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xA30A8; ?RegDWORD@@YA_NPEAUHKEY__@@PEBDPEAK@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORD(void* p0, const void* p1, void* p2) {
    using Fn = bool (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA30A8U)));
    return target(p0, p1, p2);
}

// RVA 0xA3128; ?RegDWORDPresentAndNonZero@@YA_NPEAUHKEY__@@PEBD@Z; PDB internal.
[[nodiscard]] inline bool global_RegDWORDPresentAndNonZero(void* p0, const void* p1) {
    using Fn = bool (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3128U)));
    return target(p0, p1);
}

// RVA 0xA31A0; ?WaitCallback@@YAXPEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_WAIT@@K@Z; PDB internal.
inline void global_WaitCallback(void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA31A0U)));
    target(p0, p1, p2, p3);
}

// RVA 0xA31C4; ?WaitWorker@@YAXPEAVCRegistryWatcher@@PEAU_TP_WAIT@@@Z; PDB internal.
inline void global_WaitWorker(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA31C4U)));
    target(p0, p1);
}

// RVA 0xA3300; ?DwmUpdateProxyWindow@@YAXPEAUHWND__@@0@Z; PDB internal.
inline void global_DwmUpdateProxyWindow(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3300U)));
    target(p0, p1);
}

// RVA 0xA335C; ?PromoteWindowHelper@ProxyWindow@@AEAAJPEAUHWND__@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ProxyWindow_PromoteWindowHelper(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA335CU)));
    return target(self, p0);
}

// RVA 0xA3490; ?ShouldExitThread@ProxyWindow@@UEAA_NXZ; PDB internal.
[[nodiscard]] inline bool ProxyWindow_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA3490U)));
    return target(self);
}

// RVA 0xAABB0; ?AddRef@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAABB0U)));
    return target(self);
}

// RVA 0xAAC50; ?CheckSupport@CHDRConverter@@SAJPEAUDXGI_EFFECT_DATA_TONEMAPPER_IN@@PEAUDXGI_EFFECT_DATA_TONEMAPPER_OUT@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_CheckSupport(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAC50U)));
    return target(p0, p1, p2);
}

// RVA 0xAADD8; ?Cleanup@CHDRConverter@@AEAAX_N@Z; PDB internal.
inline void CHDRConverter_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAADD8U)));
    target(self, p0);
}

// RVA 0xAAEB0; ?CreateEffect@AutoHDR@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t AutoHDR_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAEB0U)));
    return target(self, p0, p1);
}

// RVA 0xAAF3C; ?DetermineOutputFormat@CHDRConverter@@AEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DetermineOutputFormat(void* self, void* p0, std::uint32_t p1, void* p2, const void* p3, const void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, const void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAAF3CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xAB08C; ?DeterminePaperWhiteNits@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_DeterminePaperWhiteNits(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB08CU)));
    return target(self, p0);
}

// RVA 0xAB180; ?Flush@CHDRConverter@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB180U)));
    return target(self);
}

// RVA 0xAB1CC; ?GetCompensatedMaxLuminance@CHDRConverter@@AEAAJAEAM@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_GetCompensatedMaxLuminance(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB1CCU)));
    return target(self, p0);
}

// RVA 0xAB454; ?InitializeInternal@CHDRConverter@@AEAAJPEAUIUnknown@@AEBW4DXGI_FORMAT@@1I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_InitializeInternal(void* self, void* p0, const void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB454U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xAB948; ?OnPaperWhiteBrightnessChange@CHDRConverter@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnPaperWhiteBrightnessChange(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAB948U)));
    return target(self);
}

// RVA 0xABBC4; ?OnStrengthChange@CHDRConverter@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_OnStrengthChange(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABBC4U)));
    return target(self, p0);
}

// RVA 0xABC70; ?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverter_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABC70U)));
    return target(self, p0, p1);
}

// RVA 0xABC70; ?QueryInterface@CSREffect@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABC70U)));
    return target(self, p0, p1);
}

// RVA 0xABCE8; ?ReadAutoHDRRegConfig@CHDRConverter@@CAXPEA_NPEAW4MAXTVNITS@@PEAUSCREEN_SPLIT_MODES_VALUE@@@Z; PDB internal.
inline void CHDRConverter_ReadAutoHDRRegConfig(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABCE8U)));
    target(p0, p1, p2);
}

// RVA 0xABD40; ?Release@CHDRConverter@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CHDRConverter_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABD40U)));
    return target(self);
}

// RVA 0xABD90; ?Reset@CHDRConverter@@UEAAXXZ; PDB internal.
inline void CHDRConverter_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xABD90U)));
    target(self);
}

// RVA 0xAC9B4; ?CheckSupport@CHDRConverterDx12@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAC9B4U)));
    return target(p0);
}

// RVA 0xACA30; ?Cleanup@CHDRConverterDx12@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACA30U)));
    target(self, p0);
}

// RVA 0xACAB0; ?Cleanup@CRenderPassQuad@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACAB0U)));
    target(self, p0);
}

// RVA 0xACB70; ?Cleanup@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilderDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACB70U)));
    target(self, p0);
}

// RVA 0xACCC0; ?Cleanup@WaitableFence@RenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACCC0U)));
    target(self, p0);
}

// RVA 0xACD08; ?Create3DLutResource@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Create3DLutResource(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACD08U)));
    return target(self, p0);
}

// RVA 0xACE1C; ?CreateCBSRDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xACE1CU)));
    return target(self);
}

// RVA 0xAD08C; ?CreateConstantBuffer@CShaderResourceBuilderDx12@RenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_CreateConstantBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD08CU)));
    return target(self, p0);
}

// RVA 0xAD1F8; ?CreateRenderTargetDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD1F8U)));
    return target(self);
}

// RVA 0xAD324; ?CreateRootSignatureHelper@@YAJPEAUID3D12Device4@@AEAUCD3DX12_VERSIONED_ROOT_SIGNATURE_DESC@@PEAPEAUID3D12RootSignature@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateRootSignatureHelper(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAD324U)));
    return target(p0, p1, p2);
}

// RVA 0xADD84; ?Initialize@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilderDx12_Initialize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xADD84U)));
    return target(self, p0, p1);
}

// RVA 0xAE540; ?Initialize@WaitableFence@RenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE540U)));
    return target(self, p0);
}

// RVA 0xAE5F0; ?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE5F0U)));
    return target(self, p0, p1);
}

// RVA 0xAE670; ?UpdateShaderResource@CShaderResourceBuilderDx12@RenderPassDx12@@QEAAX_NPEBUHDRConvertCb@@@Z; PDB internal.
inline void CShaderResourceBuilderDx12_UpdateShaderResource(void* self, bool p0, const void* p1) {
    using Fn = void (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE670U)));
    target(self, p0, p1);
}

// RVA 0xAE730; ?WaitForAll@CHDRConverterDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAE730U)));
    return target(self);
}

// RVA 0xAEE70; ??4?$unique_refcntptr@UID3D11InputLayout@@$0A@@@QEAAPEAUID3D11InputLayout@@AEAV?$CComPtr@UID3D11InputLayout@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11InputLayout__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEE70U)));
    return target(self, p0);
}

// RVA 0xAEE70; ??4?$unique_refcntptr@UID3D11PixelShader@@$0A@@@QEAAPEAUID3D11PixelShader@@AEAV?$CComPtr@UID3D11PixelShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11PixelShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEE70U)));
    return target(self, p0);
}

// RVA 0xAEE70; ??4?$unique_refcntptr@UID3D11SamplerState@@$0A@@@QEAAPEAUID3D11SamplerState@@AEAV?$CComPtr@UID3D11SamplerState@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11SamplerState__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEE70U)));
    return target(self, p0);
}

// RVA 0xAEE70; ??4?$unique_refcntptr@UID3D11VertexShader@@$0A@@@QEAAPEAUID3D11VertexShader@@AEAV?$CComPtr@UID3D11VertexShader@@@ATL@@@Z; PDB internal.
[[nodiscard]] inline void* unique_refcntptr_struct_ID3D11VertexShader__0__operator_2(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEE70U)));
    return target(self, p0);
}

// RVA 0xAEEB8; ?CheckSupport@CHDRConverterDx11@@SAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_CheckSupport(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAEEB8U)));
    return target(p0);
}

// RVA 0xAF000; ?Cleanup@CHDRConverterDx11@@UEAAX_N@Z; PDB internal.
inline void CHDRConverterDx11_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF000U)));
    target(self, p0);
}

// RVA 0xAF040; ?Cleanup@CRenderPassQuad@RenderPassDx11@@QEAAX_N@Z; PDB internal.
inline void CRenderPassQuad_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF040U)));
    target(self, p0);
}

// RVA 0xAFC30; ?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_UpdateHDRConvertCB(void* self, bool p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, bool, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFC30U)));
    return target(self, p0, p1);
}

// RVA 0xAFCD0; ?WaitForAll@CHDRConverterDx11@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CHDRConverterDx11_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFCD0U)));
    return target(self);
}

// RVA 0xAFD18; ?WaitForAll@CRenderPassQuad@RenderPassDx11@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CRenderPassQuad_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAFD18U)));
    return target(self);
}

// RVA 0xB058C; ?UnregisterCallback@CPaperWhiteBrightnessListener@@AEAAXK@Z; PDB internal.
inline void CPaperWhiteBrightnessListener_UnregisterCallback(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB058CU)));
    target(self, p0);
}

// RVA 0xB0FE4; ?Cleanup@CSREffect@@AEAAX_N@Z; PDB internal.
inline void CSREffect_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB0FE4U)));
    target(self, p0);
}

// RVA 0xB1070; ?CreateEffect@SREffect@@YAJIPEAPEAUISwapChainEffect@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t SREffect_CreateEffect(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1070U)));
    return target(self, p0, p1);
}

// RVA 0xB118C; ?EnsureSRConfig@@YAXXZ; PDB internal.
inline void global_EnsureSRConfig() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB118CU)));
    target();
}

// RVA 0xB1400; ?Execute@CSREffect@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1400U)));
    return target(self, p0);
}

// RVA 0xB1540; ?Flush@CSREffect@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1540U)));
    return target(self);
}

// RVA 0xB1C30; ?IsPassthrough@CSREffect@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_IsPassthrough(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1C30U)));
    return target(self);
}

// RVA 0xB1C70; ?Release@CSREffect@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CSREffect_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1C70U)));
    return target(self);
}

// RVA 0xB1D50; ?Reset@CSREffect@@UEAAXXZ; PDB internal.
inline void CSREffect_Reset(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1D50U)));
    target(self);
}

// RVA 0xB1D60; ?SetPassthrough@CSREffect@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1D60U)));
    return target(self, p0);
}

// RVA 0xB1E40; ?UpdateStatusCB@CSREffect@@AEAAJPEAUIDXGIResource@@0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffect_UpdateStatusCB(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB1E40U)));
    return target(self, p0, p1);
}

// RVA 0xB32F4; ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ; PDB internal.
inline void CDSRProvider_CacheExtensionDllPath(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB32F4U)));
    target(self);
}

// RVA 0xB3544; ?CacheVariantInfo@CDSRProvider@SREffectRenderPassDx12@@IEAAJPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_CacheVariantInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3544U)));
    return target(self, p0);
}

// RVA 0xB3D60; ?Cleanup@CSREffectDx12@@UEAAX_N@Z; PDB internal.
inline void CSREffectDx12_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3D60U)));
    target(self, p0);
}

// RVA 0xB3EB8; ?Cleanup@CShaderRenderPass@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderRenderPass_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3EB8U)));
    target(self, p0);
}

// RVA 0xB3F88; ?Cleanup@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void CShaderResourceBuilder_Cleanup(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB3F88U)));
    target(self, p0);
}

// RVA 0xB4104; ?Cleanup@WaitableFence@SREffectRenderPassDx12@@QEAAX_N@Z; PDB internal.
inline void WaitableFence_Cleanup_2(void* self, bool p0) {
    using Fn = void (*)(void*, bool);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4104U)));
    target(self, p0);
}

// RVA 0xB414C; ?CopyResourceHelper@@YAXPEAUID3D12GraphicsCommandList@@PEAUID3D12Resource@@1PEBUtagRECT@@II@Z; PDB internal.
inline void global_CopyResourceHelper(void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5) {
    using Fn = void (*)(void*, void*, void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB414CU)));
    target(p0, p1, p2, p3, p4, p5);
}

// RVA 0xB4260; ?CreateCBSRDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateCBSRDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4260U)));
    return target(self);
}

// RVA 0xB4430; ?CreateOverlayResource@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateOverlayResource(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4430U)));
    return target(self);
}

// RVA 0xB464C; ?CreateRenderTargetDescriptor@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_CreateRenderTargetDescriptor(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB464CU)));
    return target(self);
}

// RVA 0xB4778; ?CreateResources@CShaderResourceBuilder@SREffectRenderPassDx12@@AEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_CreateResources(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4778U)));
    return target(self, p0);
}

// RVA 0xB4ACC; ?DeviceSupportsCrossAdapterRT@@YA_NPEAUID3D12Device@@@Z; PDB internal.
[[nodiscard]] inline bool global_DeviceSupportsCrossAdapterRT(void* p0) {
    using Fn = bool (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4ACCU)));
    return target(p0);
}

// RVA 0xB4B44; ?EnsureRenderResourceForNode@CShaderRenderPass@SREffectRenderPassDx12@@AEAAJPEAUID3D12CommandQueue@@PEAPEAUID3D12GraphicsCommandList@@PEAPEAUID3D12DescriptorHeap@@2@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_EnsureRenderResourceForNode(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4B44U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB4CA0; ?Execute@CSREffectDx12@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Execute(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4CA0U)));
    return target(self, p0);
}

// RVA 0xB4D0C; ?Execute@CShaderRenderPass@SREffectRenderPassDx12@@QEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderRenderPass_Execute(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4D0CU)));
    return target(self, p0, p1);
}

// RVA 0xB6A8C; ?GetAspectRatioCorrectDimensions@@YAXAEBI000PEAUtagRECT@@@Z; PDB internal.
inline void global_GetAspectRatioCorrectDimensions(const void* p0, const void* p1, const void* p2, const void* p3, void* p4) {
    using Fn = void (*)(const void*, const void*, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6A8CU)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xB6B10; ?GetCurrentOverlay@CShaderRenderPass@SREffectRenderPassDx12@@AEAAPEBUDDSData@@XZ; PDB internal.
[[nodiscard]] inline const void* CShaderRenderPass_GetCurrentOverlay(void* self) {
    using Fn = const void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6B10U)));
    return target(self);
}

// RVA 0xB6BD0; ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetDSRDevice(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB6EA4; ?GetDSRDeviceFactory@@YAJPEAPEAUID3D12DSRDeviceFactory@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDSRDeviceFactory(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB6EA4U)));
    return target(p0);
}

// RVA 0xB7198; ?GetExtOutputData@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_GetExtOutputData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7198U)));
    return target(self, p0, p1);
}

// RVA 0xB74FC; ?GetInputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetInputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB74FCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB755C; ?GetOutputResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOutputResNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB755CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB75BC; ?GetOverlayResNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJPEBUDDSData@@PEAUID3D12GraphicsCommandList@@PEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetOverlayResNoRef(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB75BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7784; ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@AEBUSRSwapChainInfo@2@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDSRProvider_GetSRDesc(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7784U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB7BD4; ?GetSrcFormatIntNoRef@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAJIIPEAPEAUID3D12Resource@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CShaderResourceBuilder_GetSrcFormatIntNoRef(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB7BD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0xB8100; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_COMMON_IN@@AEAUDXGI_EFFECT_DATA_COMMON_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8100U)));
    return target(self, p0, p1);
}

// RVA 0xB8210; ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_Initialize_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8210U)));
    return target(self, p0, p1);
}

// RVA 0xB9058; ?Initialize@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12Device4@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_Initialize_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9058U)));
    return target(self, p0);
}

// RVA 0xB9100; ?InitializeCommon@CSREffectDx12@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeCommon(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9100U)));
    return target(self);
}

// RVA 0xB9360; ?InitializeSREngine@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@PEAPEAUIDSRSuperResEngine@@PEAPEAUIDSRSuperResUpscaler@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_InitializeSREngine(void* self, const void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9360U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xB9750; ?IsFallbackSR@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsFallbackSR(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9750U)));
    return target(self);
}

// RVA 0xB9760; ?IsPassthrough@CSREffectDx12@@UEBA_NXZ; PDB internal.
[[nodiscard]] inline bool CSREffectDx12_IsPassthrough(const void* self) {
    using Fn = bool (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9760U)));
    return target(self);
}

// RVA 0xB9DF4; ?RectCoversBox@@YA_NAEBUtagRECT@@HHH@Z; PDB internal.
[[nodiscard]] inline bool global_RectCoversBox(const void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = bool (*)(const void*, std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9DF4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xB9EC0; ?SetPassthrough@CSREffectDx12@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_SetPassthrough(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9EC0U)));
    return target(self, p0);
}

// RVA 0xB9F40; ?SignalFence@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_SignalFence_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9F40U)));
    return target(self, p0);
}

// RVA 0xB9FA0; ?UpdateConstantBuffer@CSREffectDx12@@UEAAJPEBUSRConstantBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_UpdateConstantBuffer(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9FA0U)));
    return target(self, p0);
}

// RVA 0xBA054; ?UpdateShaderResource@CShaderResourceBuilder@SREffectRenderPassDx12@@QEAAXPEBUSRConstantBuffer@@@Z; PDB internal.
inline void CShaderResourceBuilder_UpdateShaderResource(void* self, const void* p0) {
    using Fn = void (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA054U)));
    target(self, p0);
}

// RVA 0xBA330; ?WaitForAll@CSREffectDx12@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CSREffectDx12_WaitForAll(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA330U)));
    return target(self);
}

// RVA 0xBA3EC; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJAEB_K@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA3ECU)));
    return target(self, p0);
}

// RVA 0xBA488; ?WaitOnCPU@WaitableFence@SREffectRenderPassDx12@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnCPU_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA488U)));
    return target(self);
}

// RVA 0xBA498; ?WaitOnGPU@WaitableFence@SREffectRenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t WaitableFence_WaitOnGPU(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA498U)));
    return target(self, p0);
}

// RVA 0xBA4F0; ?WriteResourceToDisk@@YAJPEAUID3D12Resource@@IIPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteResourceToDisk(void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBA4F0U)));
    return target(p0, p1, p2, p3);
}

} // namespace windissect_calls
