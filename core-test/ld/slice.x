.slice : ALIGN(4)
{
    /* # 570
     * size: 32#
    /* core::slice::<impl [&str, usize]>::get
       core::slice::<impl [&str]>::get<usize>
     * return type: [4] struct core::option::Option<&&str>
     * parameters:  [8] self: struct &[&str]
     * parameters:  [4] index: usize
     */
    *(.text._ZN4core5slice29_$LT$impl$u20$$u5b$T$u5d$$GT$3get*)

    /* # 1036#
     * size: 22
    /* core::slice::<impl [u8]>::iter
     * return type: [8] struct core::slice::iter::Iter<u8>
     * parameters:  [8] self: struct &[u8]
     */
    /* # 1036#
     * size: 22
     * core::slice::<impl [core::fmt::rt::Placeholder]>::iter
     * return type: [8] struct core::slice::iter::Iter<core::fmt::rt::Placeholder>
     * parameters:  [8] self: struct &[core::fmt::rt::Placeholder]
     */
    /* # 1036#
     * size: 22
     * core::slice::<impl [core::fmt::rt::Argument]>::iter
     * return type: [8] struct core::slice::iter::Iter<core::fmt::rt::Argument>
     * parameters:  [8] self: struct &[core::fmt::rt::Argument]
     */
    *(.text._ZN4core5slice29_$LT$impl$u20$$u5b$T$u5d$$GT$4iter*)

    /* # 637#
     * size: 32
     * core::slice::<impl [core::fmt::rt::Argument, usize]>::get_unchecked
       core::slice::<impl [core::fmt::rt::Argument]>::get_unchecked::<usize>
     * return type: [4] &core::fmt::rt::Argument
     * parameters:  [8] self: struct &[core::fmt::rt::Argument]
     * parameters:  [4] index: usize
     */
    /* # 637#
     * size: 32
     * core::slice::<impl &str, usize>::get_unchecked
       core::slice::<impl &str>::get_unchecked::<usize>
     * return type: [4] &&str
     * parameters:  [8] self: struct &[&str]
     * parameters:  [4] index: usize
     */
    *(.text._ZN4core5slice29_$LT$impl$u20$$u5b$T$u5d$$GT$13get_unchecked*)

    /* slice/iter.rs */
    /* # 25#
     * size: 22
    * core::slice::iter::<impl core::iter::traits::collect::IntoIterator for &[u8]>::into_iter
     * return type: [8] struct core::slice::iter::Iter<u8>
     * parameters:  [8] self: struct &[u8]
     */
    *(.text._ZN4core5slice4iter87_$LT$impl$u20$core..iter..traits..collect..IntoIterator$u20$for$u20$$RF$$u5b$T$u5d$$GT$9into_iter*)
    
    /* 96#
     * size: 62
     * core::slice::iter::Iter<u8>::new
     * return type: [8] struct core::slice::iter::Iter<u8>
     * parameters:  [8] slice: struct &[u8]
     */
    /* 96#
     * size: 64
     * core::slice::iter::Iter<core::fmt::rt::Argument>::new
     * return type: [8] struct core::slice::iter::Iter<core::fmt::rt::Argument>
     * parameters:  [4] slice: struct &[core::fmt::rt::Argument]
     */
    /* 96#
     * size: 70
     * core::slice::iter::Iter<core::fmt::rt::Placeholder>::new
     * return type: [8] struct core::slice::iter::Iter<core::fmt::rt::Placeholder>
     * parameters:  [4] slice: struct &[core::fmt::rt::Placeholder]
     */
    *(.text._ZN4core5slice4iter13Iter$LT$T$GT$3new*)

    /* iter/macros.rs */
    /* # 156#
     * size: 90
     * <core::slice::iter::Iter<u8> as core::iter::traits::iterator::Iterator>::next
     * return type: [4] struct core::option::Option<&u8>
     * parameters:  [4] self: &mut core::slice::iter::Iter<u8>     
     */
    /* # 156#
     * size: 90
     * <core::slice::iter::Iter<core::fmt::rt::Argument> as core::iter::traits::iterator::Iterator>::next
     * return type: [4] struct core::option::Option<&core::fmt::rt::Argument>
     * parameters:  [4] self: &mut core::slice::iter::Iter<core::fmt::rt::Argument>
     */
    /* # 156#
     * size: 90
     * <core::slice::iter::Iter<core::fmt::rt::Placeholder> as core::iter::traits::iterator::Iterator>::next
     * return type: [4] struct core::option::Option<&core::fmt::rt::Placeholder>
     * parameters:  [4] self: &mut core::slice::iter::Iter<core::fmt::rt::Placeholder>
     */
    *(.text._ZN91_$LT$core..slice..iter..Iter$LT$T$GT$$u20$as$u20$core..iter..traits..iterator..Iterator$GT$4next*)

    /* slice/index.rs */
    /* # 213#
     * size: 42
    /* <usize as core::slice::index::SliceIndex<[&str]>>::get
     * return type: [4] struct core::option::Option<&&str>
     * parameters:  [4] self: usize
     * parameters:  [8] slice: struct &[&str]
     */
    *(.text._ZN75_$LT$usize$u20$as$u20$core..slice..index..SliceIndex$LT$$u5b$T$u5d$$GT$$GT$3get*)

    /* # 234#
     * size: 46
     * <usize as core::slice::index::SliceIndex<[core::fmt::rt::Argument]>>::get_unchecked
     * return type: [4] *const core::fmt::rt::Argument
     * parameters:  [4] self: usize
     * parameters:  [8] slice: struct *const [core::fmt::rt::Argument]
     */
    /* # 234#
     * size: 46
     * <usize as core::slice::index::SliceIndex<&str>>::get_unchecked
     * return type: [4] *const &str
     * parameters:  [4] self: usize
     * parameters:  [8] slice: struct *const [&strt]
     */
    *(.text._ZN75_$LT$usize$u20$as$u20$core..slice..index..SliceIndex$LT$$u5b$T$u5d$$GT$$GT$13get_unchecked*)
} > RAM