.ptr : ALIGN(4)
{
    /* # 804#
     * size: 20
     * core::ptr::drop_in_place<option::Guard>
     * parameters:  [4] *mut Guard
     */
    *(.text._ZN4core3ptr34drop_in_place$LT$option..Guard$GT$*)

    /* ptr/non_null.rs */
    /* # 282#
     * size: 10
     * core::ptr::non_null::NonNull<[u8]>::from_ref 
     * return type: [8] struct core::ptr::non_null::NonNull<[u8]>
     * parameters:  [8] r: struct &[u8]
     */
    /* # 282#
     * size: 10
     * core::ptr::non_null::NonNull<[core::fmt::rt::Placeholder]>::from_ref
     * return type: [8] struct core::ptr::non_null::NonNull<[core::fmt::rt::Placeholder]>
     * parameters:  [8] r: struct &[core::fmt::rt::Placeholder]
     */
    /* # 282#
     * size: 10
     * core::ptr::non_null::NonNull<[core::fmt::rt::Argument]>::from_ref
     * return type: [8] struct core::ptr::non_null::NonNull<[core::fmt::rt::Argument]>
     * parameters:  [8] r: struct &[core::fmt::rt::Argument]
     */
    *(.text._ZN4core3ptr8non_null16NonNull$LT$T$GT$8from_ref*)

    /* # 502
     * size: 14#
     * core::ptr::non_null::NonNull<[u8]>::cast 
     * return type: [4] struct core::ptr::non_null::NonNull<u8>
     * parameters:  [8] self: struct core::ptr::non_null::NonNull<[u8]>
     */
    /* # 502
     * size: 14#
     * core::ptr::non_null::NonNull<[core::fmt::rt::Argument]>::cast
     * return type: [4] struct core::ptr::non_null::NonNull<core::fmt::rt::Argument>
     * parameters:  [8] self: struct core::ptr::non_null::NonNull<[core::fmt::rt::Argument]>
     */
    /* # 502
     * size: 14#
     * core::ptr::non_null::NonNull<[core::fmt::rt::Placeholder]>::cast
     * return type: [4] struct core::ptr::non_null::NonNull<core::fmt::rt::Placeholder>
     * parameters:  [8] self: struct core::ptr::non_null::NonNull<[core::fmt::rt::Placeholder]>
     */
    *(.text._ZN4core3ptr8non_null16NonNull$LT$T$GT$4cast*)

    /* # 1682
     * size: 24#
    /* <core::ptr::non_null::NonNull<u8> as core::cmp::PartialEq>::eq
     * return type: [1] bool
     * parameters:  [4] self: &core::ptr::non_null::NonNull<u8>
     * parameters:  [4] other: &core::ptr::non_null::NonNull<u8>
     */
    /* # 1682#
     * size: 24
     * <core::ptr::non_null::NonNull<core::fmt::rt::Argument> as core::cmp::PartialEq>::eq
     * return type: [1] bool
     * parameters:  [4] self: &core::ptr::non_null::NonNull<core::fmt::rt::Argument>
     * parameters:  [4] other: &core::ptr::non_null::NonNull<core::fmt::rt::Argument>
     */
    /* # 1682#
     * size: 24
     * <core::ptr::non_null::NonNull<core::fmt::rt::Placeholder> as core::cmp::PartialEq>::eq 
     * return type: [1] bool
     * parameters:  [4] self: &core::ptr::non_null::NonNull<core::fmt::rt::Placeholder>
     * parameters:  [4] other: &core::ptr::non_null::NonNull<core::fmt::rt::Placeholder>
     */
    *(.text._ZN78_$LT$core..ptr..non_null..NonNull$LT$T$GT$$u20$as$u20$core..cmp..PartialEq$GT$2eq*)

    /* ptr/const_ptr.rs */
    /* # 1422#
     * size: 22
     * core::ptr::const_ptr::<impl *const [&str]>::len
     * return type: [4] usize
     * parameters:  [8] self: struct *const [&str]
     */
    /* # 1422#
     * size: 22
     * core::ptr::const_ptr::<impl *const core::fmt::rt::Argument>::len
     * return type: [4] usize
     * parameters:  [8] self: struct *const core::fmt::rt::Argument
     */
    *(.text._ZN4core3ptr9const_ptr43_$LT$impl$u20$$BP$const$u20$$u5b$T$u5d$$GT$3len*)

    /* ptr/metadata.rs */
    /* # 99#
     * size: 16
     * core::ptr::metadata::metadata<[core::fmt::rt::Argument]>
     * return type: [4] usize
     * parameters:  [8] ptr: struct *const [core::fmt::rt::Argument]
     */
    /* # 99#
     * size: 16
     * core::ptr::metadata::metadata<[&str]>
     * return type: [4] usize
     * parameters:  [8] ptr: struct *const [&str]
     */
    *(.text._ZN4core3ptr8metadata8metadata*)
} > RAM