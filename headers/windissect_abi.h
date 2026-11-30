// Windissect recovered ABI metadata. DO NOT EDIT.
// Portable across C++17, C++20, C++23, and C++26 draft modes.
#pragma once
#include <cstddef>
#include <cstdint>

namespace windissect_abi {
struct TypeLayout { const char* name; std::uint64_t size; const char* kind; };
struct FieldLayout { const char* owner; const char* name; std::uint32_t type_index; std::uint64_t offset; bool is_static; };
struct FieldObservation { const char* owner; const char* suggested_name; std::uint64_t offset; std::uint32_t width; const char* access; std::uint32_t evidence_rva; const char* evidence_symbol; const char* confidence; };
struct BaseLayout { const char* derived; const char* base; std::int64_t offset; bool is_virtual; const char* evidence; const char* confidence; };
struct VTableLayout { const char* name; std::uint32_t rva; std::uint32_t slots; const char* evidence; const char* confidence; };
struct VTableSlotLayout { std::uint32_t table_rva; std::uint32_t slot; std::uint32_t target_rva; const char* target_id; const char* target_name; bool ambiguous; std::int32_t this_adjustment; };

inline constexpr TypeLayout types[] = {
    {".?AVbad_alloc@std@@", 0ULL, "class"},
    {".?AVbad_array_new_length@std@@", 0ULL, "class"},
    {".?AVexception@std@@", 0ULL, "class"},
    {".?AVtype_info@@", 0ULL, "class"},
    {nullptr, 0, nullptr},
};
inline constexpr std::size_t type_count = (sizeof(types) / sizeof(types[0])) - 1;
inline constexpr FieldLayout fields[] = {
    {nullptr, nullptr, 0, 0, false},
};
inline constexpr std::size_t field_count = (sizeof(fields) / sizeof(fields[0])) - 1;
inline constexpr FieldObservation field_observations[] = {
    {nullptr, nullptr, 0, 0, nullptr, 0, nullptr, nullptr},
};
inline constexpr std::size_t field_observation_count = (sizeof(field_observations) / sizeof(field_observations[0])) - 1;
inline constexpr BaseLayout bases[] = {
    {".?AVbad_alloc@std@@", ".?AVbad_alloc@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_alloc@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_array_new_length@std@@", ".?AVbad_array_new_length@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_array_new_length@std@@", ".?AVbad_alloc@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVbad_array_new_length@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVexception@std@@", ".?AVexception@std@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {".?AVtype_info@@", ".?AVtype_info@@", -1LL, false, "msvc-rtti-base-class-descriptor", "certain"},
    {nullptr, nullptr, -1, false, nullptr, nullptr},
};
inline constexpr std::size_t base_count = (sizeof(bases) / sizeof(bases[0])) - 1;
inline constexpr VTableLayout vtables[] = {
    {"const type_info::`vftable'", 0xD93A8U, 1U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::exception::`vftable'", 0xD9558U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::bad_alloc::`vftable'", 0xD9570U, 2U, "msvc-??_7-plus-pe-rdata", "likely"},
    {"const std::bad_array_new_length::`vftable'", 0xD9588U, 63U, "msvc-??_7-plus-pe-rdata", "likely"},
    {nullptr, 0, 0, nullptr, nullptr},
};
inline constexpr std::size_t vtable_count = (sizeof(vtables) / sizeof(vtables[0])) - 1;
inline constexpr VTableSlotLayout vtable_slots[] = {
    {0xD93A8U, 0U, 0x6C6B0U, nullptr, nullptr, true, 0},
    {0xD9558U, 0U, 0x736C0U, nullptr, nullptr, true, 0},
    {0xD9558U, 1U, 0x75AF0U, nullptr, nullptr, true, 0},
    {0xD9570U, 0U, 0x736C0U, nullptr, nullptr, true, 0},
    {0xD9570U, 1U, 0x75AF0U, nullptr, nullptr, true, 0},
    {0xD9588U, 0U, 0x736C0U, nullptr, nullptr, true, 0},
    {0xD9588U, 1U, 0x75AF0U, nullptr, nullptr, true, 0},
    {0xD9588U, 2U, 0x736C0U, nullptr, nullptr, true, 0},
    {0xD9588U, 3U, 0x75AF0U, nullptr, nullptr, true, 0},
    {0xD9588U, 4U, 0x73680U, nullptr, nullptr, true, 0},
    {0xD9588U, 5U, 0x75980U, nullptr, nullptr, true, 0},
    {0xD9588U, 6U, 0x788A0U, nullptr, nullptr, true, 0},
    {0xD9588U, 7U, 0x780D0U, nullptr, nullptr, true, 0},
    {0xD9588U, 8U, 0x78AC0U, nullptr, nullptr, true, 0},
    {0xD9588U, 9U, 0x7EEE0U, nullptr, nullptr, true, 0},
    {0xD9588U, 10U, 0x78880U, nullptr, nullptr, true, 0},
    {0xD9588U, 11U, 0x780B0U, nullptr, nullptr, true, 0},
    {0xD9588U, 12U, 0x78AA0U, nullptr, nullptr, true, 0},
    {0xD9588U, 13U, 0x5DFB0U, nullptr, nullptr, true, 0},
    {0xD9588U, 14U, 0x44D40U, nullptr, nullptr, true, 0},
    {0xD9588U, 15U, 0x7CD30U, nullptr, nullptr, true, 0},
    {0xD9588U, 16U, 0x53C80U, nullptr, nullptr, true, 0},
    {0xD9588U, 17U, 0x35F30U, nullptr, nullptr, true, 0},
    {0xD9588U, 18U, 0x21700U, nullptr, nullptr, true, 0},
    {0xD9588U, 19U, 0x5E790U, nullptr, nullptr, true, 0},
    {0xD9588U, 20U, 0x5A800U, nullptr, nullptr, true, 0},
    {0xD9588U, 21U, 0x50D80U, nullptr, nullptr, true, 0},
    {0xD9588U, 22U, 0x7EC70U, nullptr, nullptr, true, 0},
    {0xD9588U, 23U, 0x78870U, nullptr, nullptr, true, 0},
    {0xD9588U, 24U, 0x780A0U, nullptr, nullptr, true, 0},
    {0xD9588U, 25U, 0x78A90U, nullptr, nullptr, true, 0},
    {0xD9588U, 26U, 0x78910U, nullptr, nullptr, true, 0},
    {0xD9588U, 27U, 0x78F80U, nullptr, nullptr, true, 0},
    {0xD9588U, 28U, 0x78850U, nullptr, nullptr, true, 0},
    {0xD9588U, 29U, 0x4E160U, nullptr, nullptr, true, 0},
    {0xD9588U, 30U, 0x78A20U, nullptr, nullptr, true, 0},
    {0xD9588U, 31U, 0x78BC0U, nullptr, nullptr, true, 0},
    {0xD9588U, 32U, 0x78E10U, nullptr, nullptr, true, 0},
    {0xD9588U, 33U, 0x78630U, nullptr, nullptr, true, 0},
    {0xD9588U, 34U, 0x5FAC0U, nullptr, nullptr, true, 0},
    {0xD9588U, 35U, 0x7DB50U, nullptr, nullptr, true, 0},
    {0xD9588U, 36U, 0x5A950U, nullptr, nullptr, true, 0},
    {0xD9588U, 37U, 0x2AC80U, nullptr, nullptr, true, 0},
    {0xD9588U, 38U, 0x2F7F0U, nullptr, nullptr, true, 0},
    {0xD9588U, 39U, 0x7FD60U, nullptr, nullptr, true, 0},
    {0xD9588U, 40U, 0x2DE60U, nullptr, nullptr, true, 0},
    {0xD9588U, 41U, 0x458E0U, nullptr, nullptr, true, 0},
    {0xD9588U, 42U, 0x7F930U, nullptr, nullptr, true, 0},
    {0xD9588U, 43U, 0x7E910U, nullptr, nullptr, true, 0},
    {0xD9588U, 44U, 0x7F760U, nullptr, nullptr, true, 0},
    {0xD9588U, 45U, 0x7DBF0U, nullptr, nullptr, true, 0},
    {0xD9588U, 46U, 0x3BE80U, nullptr, nullptr, true, 0},
    {0xD9588U, 47U, 0x603B0U, nullptr, nullptr, true, 0},
    {0xD9588U, 48U, 0x7CC30U, nullptr, nullptr, true, 0},
    {0xD9588U, 49U, 0x7DBD0U, nullptr, nullptr, true, 0},
    {0xD9588U, 50U, 0x2E560U, nullptr, nullptr, true, 0},
    {0xD9588U, 51U, 0x63AF0U, nullptr, nullptr, true, 0},
    {0xD9588U, 52U, 0x7C800U, nullptr, nullptr, true, 0},
    {0xD9588U, 53U, 0x7C7B0U, nullptr, nullptr, true, 0},
    {0xD9588U, 54U, 0x2E530U, nullptr, nullptr, true, 0},
    {0xD9588U, 55U, 0x7DB20U, nullptr, nullptr, true, 0},
    {0xD9588U, 56U, 0x53D40U, nullptr, nullptr, true, 0},
    {0xD9588U, 57U, 0x78610U, nullptr, nullptr, true, 0},
    {0xD9588U, 58U, 0x62D50U, nullptr, nullptr, true, 0},
    {0xD9588U, 59U, 0x62D50U, nullptr, nullptr, true, 0},
    {0xD9588U, 60U, 0x62D50U, nullptr, nullptr, true, 0},
    {0xD9588U, 61U, 0x7EAB0U, nullptr, nullptr, true, 0},
    {0xD9588U, 62U, 0x78020U, nullptr, nullptr, true, 0},
    {0, 0, 0, nullptr, nullptr, true, 0},
};
inline constexpr std::size_t vtable_slot_count = (sizeof(vtable_slots) / sizeof(vtable_slots[0])) - 1;
}
