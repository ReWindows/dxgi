//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const type_info::`vftable'", rva: 0xD93A8, first_slot: 0, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const std::exception::`vftable'", rva: 0xD9558, first_slot: 1, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0xD9570, first_slot: 3, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const std::bad_array_new_length::`vftable'", rva: 0xD9588, first_slot: 5, slot_count: 63, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0xD93A8, slot: 0, byte_offset: 0, target_rva: 0x6C6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9558, slot: 0, byte_offset: 0, target_rva: 0x736C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9558, slot: 1, byte_offset: 8, target_rva: 0x75AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9570, slot: 0, byte_offset: 0, target_rva: 0x736C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9570, slot: 1, byte_offset: 8, target_rva: 0x75AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 0, byte_offset: 0, target_rva: 0x736C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 1, byte_offset: 8, target_rva: 0x75AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 2, byte_offset: 16, target_rva: 0x736C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 3, byte_offset: 24, target_rva: 0x75AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 4, byte_offset: 32, target_rva: 0x73680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 5, byte_offset: 40, target_rva: 0x75980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 6, byte_offset: 48, target_rva: 0x788A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 7, byte_offset: 56, target_rva: 0x780D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 8, byte_offset: 64, target_rva: 0x78AC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 9, byte_offset: 72, target_rva: 0x7EEE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 10, byte_offset: 80, target_rva: 0x78880, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 11, byte_offset: 88, target_rva: 0x780B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 12, byte_offset: 96, target_rva: 0x78AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 13, byte_offset: 104, target_rva: 0x5DFB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 14, byte_offset: 112, target_rva: 0x44D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 15, byte_offset: 120, target_rva: 0x7CD30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 16, byte_offset: 128, target_rva: 0x53C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 17, byte_offset: 136, target_rva: 0x35F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 18, byte_offset: 144, target_rva: 0x21700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 19, byte_offset: 152, target_rva: 0x5E790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 20, byte_offset: 160, target_rva: 0x5A800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 21, byte_offset: 168, target_rva: 0x50D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 22, byte_offset: 176, target_rva: 0x7EC70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 23, byte_offset: 184, target_rva: 0x78870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 24, byte_offset: 192, target_rva: 0x780A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 25, byte_offset: 200, target_rva: 0x78A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 26, byte_offset: 208, target_rva: 0x78910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 27, byte_offset: 216, target_rva: 0x78F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 28, byte_offset: 224, target_rva: 0x78850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 29, byte_offset: 232, target_rva: 0x4E160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 30, byte_offset: 240, target_rva: 0x78A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 31, byte_offset: 248, target_rva: 0x78BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 32, byte_offset: 256, target_rva: 0x78E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 33, byte_offset: 264, target_rva: 0x78630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 34, byte_offset: 272, target_rva: 0x5FAC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 35, byte_offset: 280, target_rva: 0x7DB50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 36, byte_offset: 288, target_rva: 0x5A950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 37, byte_offset: 296, target_rva: 0x2AC80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 38, byte_offset: 304, target_rva: 0x2F7F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 39, byte_offset: 312, target_rva: 0x7FD60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 40, byte_offset: 320, target_rva: 0x2DE60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 41, byte_offset: 328, target_rva: 0x458E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 42, byte_offset: 336, target_rva: 0x7F930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 43, byte_offset: 344, target_rva: 0x7E910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 44, byte_offset: 352, target_rva: 0x7F760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 45, byte_offset: 360, target_rva: 0x7DBF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 46, byte_offset: 368, target_rva: 0x3BE80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 47, byte_offset: 376, target_rva: 0x603B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 48, byte_offset: 384, target_rva: 0x7CC30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 49, byte_offset: 392, target_rva: 0x7DBD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 50, byte_offset: 400, target_rva: 0x2E560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 51, byte_offset: 408, target_rva: 0x63AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 52, byte_offset: 416, target_rva: 0x7C800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 53, byte_offset: 424, target_rva: 0x7C7B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 54, byte_offset: 432, target_rva: 0x2E530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 55, byte_offset: 440, target_rva: 0x7DB20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 56, byte_offset: 448, target_rva: 0x53D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 57, byte_offset: 456, target_rva: 0x78610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 58, byte_offset: 464, target_rva: 0x62D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 59, byte_offset: 472, target_rva: 0x62D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 60, byte_offset: 480, target_rva: 0x62D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 61, byte_offset: 488, target_rva: 0x7EAB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xD9588, slot: 62, byte_offset: 496, target_rva: 0x78020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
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
