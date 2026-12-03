//! Numeric traits and functions for the built-in numeric types.

//# 3
#![stable(feature = "rust1", since = "1.0.0")]

//# 80
use crate::{intrinsics, mem};

//# 41
#[macro_use]
mod int_macros; // import int_impl!
#[macro_use]
mod uint_macros; // import uint_impl!

//# 46
mod error;

//# 66
#[stable(feature = "try_from", since = "1.34.0")]
pub use error::TryFromIntError;

//# 85
macro_rules! u8_xe_bytes_doc {
    () => {
        "

**Note**: This function is meaningless on `u8`. Byte order does not exist as a
concept for byte-sized integers. This function is only provided in symmetry
with larger integer types.

"
    };
}

//# 110
macro_rules! usize_isize_to_xe_bytes_doc {
    () => {
        "

**Note**: This function returns an array of length 2, 4 or 8 bytes
depending on the target pointer size.

"
    };
}

//# 246
impl i8 {
    int_impl! {
        Self = i8,
        ActualT = i8,
        UnsignedT = u8,
        BITS = 8,
        BITS_MINUS_ONE = 7,
        swap_op = "0x12",
        swapped = "0x12",
        le_bytes = "[0x12]",
        be_bytes = "[0x12]",
        to_xe_bytes_doc = i8_xe_bytes_doc!(),
        bound_condition = "",
    }
}

//# 270
impl i16 {
    int_impl! {
        Self = i16,
        ActualT = i16,
        UnsignedT = u16,
        BITS = 16,
        BITS_MINUS_ONE = 15,
        swap_op = "0x1234",
        swapped = "0x3412",
        le_bytes = "[0x34, 0x12]",
        be_bytes = "[0x12, 0x34]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 294
impl i32 {
    int_impl! {
        Self = i32,
        ActualT = i32,
        UnsignedT = u32,
        BITS = 32,
        BITS_MINUS_ONE = 31,
        swap_op = "0x12345678",
        swapped = "0x78563412",
        le_bytes = "[0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 318
impl i64 {
    int_impl! {
        Self = i64,
        ActualT = i64,
        UnsignedT = u64,
        BITS = 64,
        BITS_MINUS_ONE = 63,
        swap_op = "0x1234567890123456",
        swapped = "0x5634129078563412",
        le_bytes = "[0x56, 0x34, 0x12, 0x90, 0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78, 0x90, 0x12, 0x34, 0x56]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 342
impl i128 {
    int_impl! {
        Self = i128,
        ActualT = i128,
        UnsignedT = u128,
        BITS = 128,
        BITS_MINUS_ONE = 127,
        swap_op = "0x12345678901234567890123456789012",
        swapped = "0x12907856341290785634129078563412",
        le_bytes = "[0x12, 0x90, 0x78, 0x56, 0x34, 0x12, 0x90, 0x78, \
            0x56, 0x34, 0x12, 0x90, 0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78, 0x90, 0x12, 0x34, 0x56, \
            0x78, 0x90, 0x12, 0x34, 0x56, 0x78, 0x90, 0x12]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 368
#[cfg(target_pointer_width = "16")]
//# 369
impl isize {

}

//# 393
#[cfg(target_pointer_width = "32")]
//# 394
impl isize {
    int_impl! {
        Self = isize,
        ActualT = i32,
        UnsignedT = usize,
        BITS = 32,
        BITS_MINUS_ONE = 31,
        swap_op = "0x12345678",
        swapped = "0x78563412",
        le_bytes = "[0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78]",
        to_xe_bytes_doc = usize_isize_to_xe_bytes_doc!(),
        bound_condition = " on 32-bit targets",
    }
}

//# 418
#[cfg(target_pointer_width = "64")]
//# 419
impl isize {

}

//# 446
//#
//# This was the first inherent implementation, until now we wrote only
//# trait implementations, which are allowed in any crate.
//# 
//# Under Rust's orphan rules, any crate that defines a trait (Copy, Clone,
//# Hash, PartialEq) is allowed to implement that trait for primitive types
//# (u32, isize, bool). Since - till now - your crate defined Copy, Clone, and
//# Hash, rustc allowed those impl blocks without needing #![rustc_coherence_is_core].
//#
//# Defining methods directly on a primitive type (impl usize { pub const
//# fn to_ne_bytes(...) }) attaches methods globally to a compiler built-in type
//# rather than scoping them to a trait. Because inherent methods don't belong to any
//# trait that can be imported/disambiguated, rustc forbids all crates from writing
//# impl u32 { ... } except the single crate marked with #![rustc_coherence_is_core].
//#
//# Adding #![rustc_coherence_is_core] now also unlocks other core-exclusive privileges
//# you will need later, such as:
//# - Inherent methods on slices (impl<T> [T]), raw pointers (impl<T> *const T), str,
//# bool, and char.
//# - • Fundamental trait coherence rules (#[fundamental] on &T, &mut T, Pin<P>).
//#
//# 446
impl u8 {
    //# 447
    uint_impl! {
        Self = u8,
        ActualT = u8,
        SignedT = i8,
        BITS = 8,
        BITS_MINUS_ONE = 7,
        MAX = 255,
        swap_op = "0x12",
        swapped = "0x12",
        le_bytes = "[0x12]",
        be_bytes = "[0x12]",
        to_xe_bytes_doc = u8_xe_bytes_doc!(),
        bound_condition = "",
    }
}

//# 1083
impl u16 {
    //# 1084
    uint_impl! {
        Self = u16,
        ActualT = u16,
        SignedT = i16,
        BITS = 16,
        BITS_MINUS_ONE = 15,
        MAX = 65535,
        swap_op = "0x1234",
        swapped = "0x3412",
        le_bytes = "[0x34, 0x12]",
        be_bytes = "[0x12, 0x34]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 1133
impl u32 {
    //# 1034
    uint_impl! {
        Self = u32,
        ActualT = u32,
        SignedT = i32,
        BITS = 32,
        BITS_MINUS_ONE = 31,
        MAX = 4294967295,
        swap_op = "0x12345678",
        swapped = "0x78563412",
        le_bytes = "[0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 1159
impl u64 {
    //# 1160
    uint_impl! {
        Self = u64,
        ActualT = u64,
        SignedT = i64,
        BITS = 64,
        BITS_MINUS_ONE = 63,
        MAX = 18446744073709551615,
        swap_op = "0x1234567890123456",
        swapped = "0x5634129078563412",
        le_bytes = "[0x56, 0x34, 0x12, 0x90, 0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78, 0x90, 0x12, 0x23, 0x56]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 1185
impl u128 {
    //# 1186
    uint_impl! {
        Self = u128,
        ActualT = u128,
        SignedT = i128,
        BITS = 128,
        BITS_MINUS_ONE = 127,
        MAX = 340282366920938463463374607431768211455,
        swap_op = "0x1234567890123456",
        swapped = "0x5634129078563412",
        le_bytes = "[0x12, 0x90, 0x78, 0x56, 0x34, 0x12, 0x90, 0x78, \
            0x56, 0x34, 0x12, 0x90, 0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78, 0x90, 0x12, 0x23, 0x56, \
            0x78, 0x90, 0x12, 0x34, 0x56, 0x78, 0x90, 0x12]",
        to_xe_bytes_doc = "",
        bound_condition = "",
    }
}

//# 1213
#[cfg(target_pointer_width = "16")]
//# 1214
impl usize {

}

//# 1240
#[cfg(target_pointer_width = "32")]
//# 1241
impl usize {
    //# 1034
    uint_impl! {
        Self = usize,
        ActualT = u32,
        SignedT = isize,
        BITS = 32,
        BITS_MINUS_ONE = 31,
        MAX = 65535,
        swap_op = "0x12345678",
        swapped = "0x78563412",
        le_bytes = "[0x78, 0x56, 0x34, 0x12]",
        be_bytes = "[0x12, 0x34, 0x56, 0x78]",
        to_xe_bytes_doc = usize_isize_to_xe_bytes_doc!(),
        bound_condition = " on 32-bit targets",
    }
}

//# 1267
#[cfg(target_pointer_width = "64")]
//# 1268
impl usize {

}
