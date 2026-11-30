// Windissect signature-verified virtual-slot helpers. DO NOT EDIT.
#pragma once
#include <cstdint>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed vcalls currently require the Windows x64 ABI"
#endif

namespace windissect_vcalls {

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CModule_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CModule_vslot_1_Lock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CModule_vslot_2_Unlock(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CModule_vslot_3_GetLockCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CModule_vslot_4_GetGITPtr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CModule_vslot_5_AddCommonRGSReplacements(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool ThreadAffinitizedWorkerThread_enum_MUTEX_COMMANDS_vslot_1_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_class_CDXGISwapChain__class_CDXGIFactory_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedObject_vslot_0_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedObject_vslot_1_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
inline void ILockOwner_vslot_3_LOEnter(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void ILockOwner_vslot_4_LOLeave(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ILockOwner_vslot_5_LOTryEnter(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIFactoryTest_vslot_3_GetVidPnSourceId(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryPartner_vslot_6_ApplicationPresentationMode(void* self, void* p0, void* p1, void* p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDisplayControl_vslot_3_IsStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIDisplayControl_vslot_4_SetStereoEnabled(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDebugProducer_vslot_3_DumpProducer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDebugProducer_vslot_4_DumpObject(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIDebugProducer_vslot_5_GetSummaryInfoQueueMessageID(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryDWM_vslot_3_CreateSwapChain(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryDWM2_vslot_3_CreateSwapChainDWM(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryDWM2_vslot_4_CreateSwapChainDDA(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryMedia_vslot_3_CreateSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryMedia_vslot_4_CreateDecodeSwapChainForCompositionSurfaceHandle(void* self, void* p0, void* p1, void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactoryInternal_vslot_3_CreateSwapPoolInternal(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIFactoryInternal_vslot_4_RegisterStereoStatusWinRTDisplayPropertiesCB(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIFactoryInternal_vslot_5_UnregisterStereoStatusWinRTDisplayPropertiesCB(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIFactory5_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIFactory5_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_5_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_7_EnumAdapters(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_8_MakeWindowAssociation(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_9_GetWindowAssociation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_10_CreateSwapChain(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_11_CreateSoftwareAdapter(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_12_EnumAdapters1(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_13_IsCurrent(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_14_IsWindowedStereoEnabled(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_15_CreateSwapChainForHwnd(void* self, void* p0, void* p1, const void* p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_16_CreateSwapChainForCoreWindow(void* self, void* p0, void* p1, const void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_17_GetSharedResourceAdapterLuid(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_18_RegisterStereoStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_19_RegisterStereoStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0, p1);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIFactory5_vslot_20_UnregisterStereoStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_21_RegisterOcclusionStatusWindow(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_22_RegisterOcclusionStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIFactory5_vslot_23_UnregisterOcclusionStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    function_ptr(self, p0);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_24_CreateSwapChainForComposition(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIFactory5_vslot_25_GetCreationFlags(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIFactory5_vslot_27_EnumWarpAdapter(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1);
}

// Slot 29; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIFactory5_vslot_29_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputPartner_vslot_3_ModifyGammaControl(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_3_HasDDAClient(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_4_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_5_FindClosestMatchingModeFromDesktop(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_6_WaitForVBlankOrObjects(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_7_SetSyncRefreshCountWaitTarget(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_8_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_9_GetVBlankEvent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_10_IsIndependentFlipSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_11_GetMultiplaneOverlayCaps(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_0_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_1_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_2(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_2(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutput6_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutput6_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_3_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_5_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_6_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_7_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_9_FindClosestMatchingMode(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_10_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_11_TakeOwnership(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIOutput6_vslot_12_ReleaseOwnership(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    function_ptr(self);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_13_GetGammaControlCapabilities(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_14_SetGammaControl(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_15_GetGammaControl(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_16_SetDisplaySurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_17_GetDisplaySurfaceData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_18_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_20_FindClosestMatchingMode1(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_21_GetDisplaySurfaceData1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_22_DuplicateOutput(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_23_SupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_26_DuplicateOutput1(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_27_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_28_CheckHardwareCompositionSupport(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIOutput6_vslot_33_GetHMonitor(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self);
}

// Slot 34; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIOutput6_vslot_34_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapterDWM_vslot_3_OpenKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapterDWM_vslot_4_CloseKernelHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapterDWM_vslot_5_EnumOutputs2(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIAdapterInternal2_vslot_6_RetireUsage(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIAdapterInternal2_vslot_7_SetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIAdapterInternal2_vslot_8_GetAdapterCapabilities(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool IDXGIAdapterInternal2_vslot_9_IsWARP(void* self) {
    using Fn = bool (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIAdapterInternal2_vslot_10_GetPrimaryVidPnSourceId(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool IDXGIAdapterInternal2_vslot_12_MismatchedVendorLda(void* self) {
    using Fn = bool (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool IDXGIAdapterInternal2_vslot_13_IsLda(void* self) {
    using Fn = bool (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedFactoryChild_vslot_0_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedFactoryChild_vslot_1_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_3(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_3(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIAdapter4_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIAdapter4_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_3_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_5_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_6_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_7_EnumOutputs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_8_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_9_CheckInterfaceSupport(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_10_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_11_GetDesc2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_12_RegisterHardwareContentProtectionTeardownStatusEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIAdapter4_vslot_13_UnregisterHardwareContentProtectionTeardownStatus(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_16_RegisterVideoMemoryBudgetChangeNotificationEvent(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIAdapter4_vslot_17_UnregisterVideoMemoryBudgetChangeNotification(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIAdapter4_vslot_18_GetDesc3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0);
}

// Slot 24; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIAdapter4_vslot_24_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainTest_vslot_3_HasProxyFrontBufferSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainTest_vslot_4_GetFrameStatisticsTest(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGISwapChainTest_vslot_5_EmulateXBOXBehavior(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_3_PresentBuffer(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_4_SetSourceRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_5_SetTargetRect(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_6_SetDestSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_7_GetSourceRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_8_GetTargetRect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIDecodeSwapChain_vslot_9_GetDestSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainInternal_vslot_3_AcquireBuffer(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainInternal_vslot_4_GetResourceParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainInternal_vslot_5_GetCurrentCommandQueue(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainMedia_vslot_3_GetFrameStatisticsMedia(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainMedia_vslot_4_SetPresentDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainPartner_vslot_10_GetFrameStatisticsPartner(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_16_PresentDWM(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, std::uint32_t p4, const void* p5, void* p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, std::uint32_t, const void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_17_GetLogicalSurfaceHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_18_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_19_GetCompositionSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_20_GetFrameStatisticsDWM(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_21_GetMultiplaneOverlayCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_22_CheckMultiplaneOverlaySupport(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_24_CheckPresentDurationSupport(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_25_SetPrivateFrameDuration(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self, p0);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_26_SetHardwareProtection(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_27_GetHardwareProtection(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_29_SwapBuffers(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChainDWM1_vslot_30_CheckDwmVidPnOwnership(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_4(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_4(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted2_vslot_3_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted2_vslot_4_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted2_vslot_7_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted2_vslot_8_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGISwapChain4_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGISwapChain4_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_3_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_5_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_6_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_8_Present(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_9_GetBuffer(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_10_SetFullscreenState(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_11_GetFullscreenState(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_12_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_14_ResizeTarget(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_15_GetContainingOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_16_GetFrameStatistics(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_17_GetLastPresentCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_18_GetDesc1(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_19_GetFullscreenDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_20_GetHwnd(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_21_GetCoreWindow(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_22_Present1(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_23_IsTemporaryMonoSupported(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_24_GetRestrictToOutput(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_25_SetBackgroundColor(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self, p0);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_26_GetBackgroundColor(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_28_GetRotation(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_29_SetSourceSize(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_30_GetSourceSize(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0, p1);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_31_SetMaximumFrameLatency(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_32_GetMaximumFrameLatency(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGISwapChain4_vslot_33_GetFrameLatencyWaitableObject(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_34_SetMatrixTransform(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0);
}

// Slot 35; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_35_GetMatrixTransform(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[35]));
    return function_ptr(self, p0);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGISwapChain4_vslot_36_GetCurrentBackBufferIndex(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self);
}

// Slot 41; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGISwapChain4_vslot_41_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[41]));
    return function_ptr(self, p0);
}

// Slot 42; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISwapChain4_vslot_42_LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[42]));
    return function_ptr(self);
}

// Slot 43; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGISwapChain4_vslot_43_LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[43]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDXGIIUnknownNotifier_void__class_CDXGIOutput_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool ProxyWindow_vslot_1_ShouldExitThread(void* self) {
    using Fn = bool (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std__length_error_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std__length_error_vslot_1_what(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std__error_category_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std__error_category_vslot_4_equivalent(const void* self, const void* p0, std::int32_t p1) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std__error_category_vslot_5_equivalent(const void* self, std::int32_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std___Generic_error_category_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std___Generic_error_category_vslot_1_name(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___Generic_error_category_vslot_4_equivalent(const void* self, const void* p0, std::int32_t p1) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___Generic_error_category_vslot_5_equivalent(const void* self, std::int32_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std___Iostream_error_category_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std___Iostream_error_category_vslot_1_name(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___Iostream_error_category_vslot_4_equivalent(const void* self, const void* p0, std::int32_t p1) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___Iostream_error_category_vslot_5_equivalent(const void* self, std::int32_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std___System_error_category_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std___System_error_category_vslot_1_name(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___System_error_category_vslot_4_equivalent(const void* self, const void* p0, std::int32_t p1) {
    using Fn = bool (*)(const void*, const void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool std___System_error_category_vslot_5_equivalent(const void* self, std::int32_t p0, const void* p1) {
    using Fn = bool (*)(const void*, std::int32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* type_info_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CSourceBits_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_vslot_0_DisplayConfigGetDeviceInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDXGKernelEnumeration_vslot_1_D3DKMTEscape(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std__bad_alloc_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std__bad_alloc_vslot_1_what(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_3_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_6_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_8_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_9_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_10_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_14_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
inline void TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_15_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_18_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_21_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_22_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_23_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_27_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_28_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_29_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_31_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_32_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
inline void TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_33_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    function_ptr(self, p0);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_36_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self);
}

// Slot 41; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_41_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[41]));
    return function_ptr(self);
}

// Slot 42; identity_ambiguous=false; ABI-equivalent=true.
inline void TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_42_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[42]));
    function_ptr(self, p0, p1);
}

// Slot 44; identity_ambiguous=false; ABI-equivalent=true.
inline void TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_44_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[44]));
    function_ptr(self, p0);
}

// Slot 47; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_47_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[47]));
    return function_ptr(self, p0, p1);
}

// Slot 50; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* TComObject_class_CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceT_ce79ff0bf97dbf82_vslot_50_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[50]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_vslot_3_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPublicUseCountWatcher_vslot_4_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void CPublicUseCountWatcher_vslot_5_UCBreakCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
inline void CPublicUseCountWatcher_vslot_6_UCEstablishCyclicReferences(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void CPublicUseCountWatcher_vslot_7_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPublicUseCountWatcher_vslot_8_UCQueryInterface(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedFactoryChild_vslot_0_TakeLock_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedFactoryChild_vslot_1_ReleaseLock_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_0_TakeLock_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CLockedIndirectFactoryChild_class_CDXGIAdapter_vslot_1_ReleaseLock_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputPartner_vslot_3_ModifyGammaControl_2(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_3_HasDDAClient_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_4_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_5_FindClosestMatchingModeFromDesktop_2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_6_WaitForVBlankOrObjects_2(void* self, std::uint32_t p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_7_SetSyncRefreshCountWaitTarget_2(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_8_GetFrameStatisticsDWM_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_9_GetVBlankEvent_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_10_IsIndependentFlipSupported_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDWM_vslot_11_GetMultiplaneOverlayCaps_2(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_5(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_5(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_0_QueryInterface_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutput6_vslot_1_AddRef_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutput6_vslot_2_Release_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_3_SetPrivateData_2(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_4_SetPrivateDataInterface_2(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_5_GetPrivateData_2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_6_GetParent_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_7_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_9_FindClosestMatchingMode_2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_10_WaitForVBlank_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_11_TakeOwnership_2(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIOutput6_vslot_12_ReleaseOwnership_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    function_ptr(self);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_13_GetGammaControlCapabilities_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_14_SetGammaControl_2(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_15_GetGammaControl_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_16_SetDisplaySurface_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_17_GetDisplaySurfaceData_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_18_GetFrameStatistics_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_20_FindClosestMatchingMode1_2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_21_GetDisplaySurfaceData1_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_22_DuplicateOutput_2(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_26_DuplicateOutput1_2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_27_GetDesc1_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutput6_vslot_28_CheckHardwareCompositionSupport_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIOutput6_vslot_33_GetHMonitor_2(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self);
}

// Slot 34; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIOutput6_vslot_34_abi_equivalent_2(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* com_error_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void ATL__CComObject_class_CDXGIOutputDuplication_vslot_0_TakeLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void ATL__CComObject_class_CDXGIOutputDuplication_vslot_1_ReleaseLock(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_6(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_6(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutputDuplication_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIOutputDuplication_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_6_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIOutputDuplication_vslot_7_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_8_AcquireNextFrame(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_9_GetFrameDirtyRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_10_GetFrameMoveRects(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_11_GetFramePointerShape(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_12_MapDesktopSurface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_13_UnMapDesktopSurface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIOutputDuplication_vslot_14_ReleaseFrame(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self);
}

// Slot 15; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIOutputDuplication_vslot_15_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CSourceBitsDIBSection_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsDIBSection_vslot_1_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsDIBSection_vslot_2_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsDIBSection_vslot_3_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CSourceBitsExistingDXGISurface_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsExistingDXGISurface_vslot_1_Map(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsExistingDXGISurface_vslot_2_Unmap(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
inline void CSourceBitsExistingDXGISurface_vslot_3_GetDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool CCloserDMF_4_vslot_0_CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool CCloserDMF_3_vslot_0_CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool CCloserDMF_2_vslot_0_CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool CCloserDMF_1_vslot_0_CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool CCloserDMF_0_vslot_0_CloserDMF(const void* self, const void* p0, const void* p1) {
    using Fn = bool (*)(const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_3_Present(void* self, const void* p0, std::uint32_t p1, void* p2, void* p3, std::uint32_t p4, std::uint32_t p5, void* p6) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*, void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_6_CreateSurfaceInternal(void* self, void* p0, void* p1, void* p2, const void* p3, std::uint32_t p4, std::uint32_t p5, std::uint32_t p6, std::uint32_t p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_8_SetDisplayMode(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_9_GetGammaCaps(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_10_OpenSharedResource(void* self, void* p0, std::int32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_14_Flush(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_15_AcquireResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_18_GetDesc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_21_CheckDirectFlipSupport(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_22_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_23_GetFlipExSemaphoreHandle(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_27_GetMultiplaneOverlayCaps(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_28_GetMultiplaneOverlayGroupCaps(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_29_CheckMultiplaneOverlaySupport(void* self, void* p0, std::uint32_t p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, const void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_31_OpenSharedResource1(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_32_CheckPresentDurationSupport(void* self, std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_33_RemoveDevice(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    function_ptr(self, p0);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_36_DriverSupportsOverlays(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self);
}

// Slot 41; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_41_IsXBOX(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[41]));
    return function_ptr(self);
}

// Slot 42; identity_ambiguous=false; ABI-equivalent=true.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_42_GetHardwareProtectionCaps(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[42]));
    function_ptr(self, p0, p1);
}

// Slot 44; identity_ambiguous=false; ABI-equivalent=true.
inline void CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_44_ResolveSharedResource(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[44]));
    function_ptr(self, p0);
}

// Slot 47; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CD3D12DeviceTemplate_struct_ID3D12Device__struct_ID3D12DeviceTest__struct_ID3D1_cfb5482dbd84d94a_vslot_47_OpenFence(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[47]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t InterfaceAndModuleRef_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t InterfaceAndModuleRef_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t InterfaceAndModuleRef_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* InterfaceAndModuleRef_vslot_3_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_3_UCAddUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_4_UCReleaseUse(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_5_LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_6_LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_7_UCDestroy(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self);
}

// Slot 8; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IUseCounted_vslot_8_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted_vslot_9_LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_10_LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_3_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_5_GetPrivateData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_6_GetParent(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_7_GetDevice(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_8_GetSharedHandle(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_13_CreateSharedHandle(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISurface_vslot_8_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted_vslot_0_QueryInterface_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_1_AddRef_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_2_Release_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_3_UCAddUse_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted_vslot_4_UCReleaseUse_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_5_LUCBeginLayerDestruction_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_6_LUCBeginLayerDestruction_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_7_UCDestroy_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self);
}

// Slot 8; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IUseCounted_vslot_8_abi_equivalent_2(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted_vslot_9_LUCCompleteLayerConstruction_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted_vslot_10_LUCBeginLayerDestruction_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_3_SetPrivateData_2(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_4_SetPrivateDataInterface_2(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_5_GetPrivateData_2(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_6_GetParent_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_7_GetDevice_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_8_GetSharedHandle_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_13_CreateSharedHandle_2(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 5; identity_ambiguous=true; ABI-equivalent=true.
inline void IUseCounted_vslot_5_abi_equivalent(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    function_ptr(self);
}

// Slot 6; identity_ambiguous=true; ABI-equivalent=true.
inline void IUseCounted_vslot_6_abi_equivalent(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_3_SetPrivateData_3(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_4_SetPrivateDataInterface_3(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_5_GetPrivateData_3(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_6_GetParent_3(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_7_GetDevice_3(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_8_GetSharedHandle_3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_9_abi_equivalent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 11; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_11_abi_equivalent(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIResource1_vslot_13_CreateSharedHandle_3(void* self, const void* p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISurface_vslot_8_GetDesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGISurface_vslot_8_GetDesc_3(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_7(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_7(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted2_vslot_3_UCAddUse_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IUseCounted2_vslot_4_UCReleaseUse_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
inline void IUseCounted2_vslot_7_UCDestroy_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IUseCounted2_vslot_8_UCQueryInterface_2(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIIndirectSwapChain_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGIIndirectSwapChain_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_3_SetPrivateData(void* self, const void* p0, std::uint32_t p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_4_SetPrivateDataInterface(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_7_AcquireBuffer(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_8_ReleaseBuffer(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_9_ReleaseAndAcquireBuffer(void* self, std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_10_GetMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_11_GetGlobalMetaData(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_12_SetGlobalMetaData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1);
}

// Slot 14; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGIIndirectSwapChain_vslot_14_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGIIndirectSwapChain_vslot_15_LUCCompleteLayerConstruction(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
inline void IDXGIIndirectSwapChain_vslot_16_LUCBeginLayerDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_8(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_8(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGILightweightDevice_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGILightweightDevice_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IDXGILightweightDevice_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGILightweightDevice_vslot_7_GetDeviceRemovedReason(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGILightweightDevice_vslot_8_GetKernelContextHandle(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGILightweightDevice_vslot_9_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_3_RegisterDestructionCallback_9(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDestructionNotifier_vslot_4_UnregisterDestructionCallback_9(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IDXGILightweightDevice_vslot_7_GetDeviceRemovedReason_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IDXGILightweightDevice_vslot_8_GetKernelContextHandle_2(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Enumeration_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Enumeration_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Enumeration_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Enumeration_vslot_3_GetCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Enumeration_vslot_4_GetItem(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* ATL__CComObject_class_CDXGI2Enumeration_vslot_5_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Display_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Display_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Display_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Display_vslot_3_GetDesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Display_vslot_4_WaitForVBlank(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Display_vslot_5_GetPowerState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 6; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* ATL__CComObject_class_CDXGI2Display_vslot_6_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Factory_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Factory_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ATL__CComObject_class_CDXGI2Factory_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Factory_vslot_3_CreateDisplayEnumeration(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ATL__CComObject_class_CDXGI2Factory_vslot_4_CreateDisplaySwapChain(void* self, void* p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 5; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* ATL__CComObject_class_CDXGI2Factory_vslot_5_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

} // namespace windissect_vcalls
