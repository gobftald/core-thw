.iter : ALIGN(4)
{
    /* iter/traits/iterator.rs */
    /* # 984#
     * size: 22
     * core::iter::traits::iterator::Iterator::enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     * parameters:  [8] self: struct core::slice::iter::Iter<core::fmt::rt::Argument>
     */
    /* # 984#
     * size: 22
     * core::iter::traits::iterator::Iterator::enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     * parameters:  [8] self: struct core::slice::iter::Iter<core::fmt::rt::Placeholder>
     */
    *(.text._ZN4core4iter6traits8iterator8Iterator9enumerate*)

    /* iter/adapters/enumerate.rs */
    /* # 24#
     * size: 116
     * core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>::new
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     * parameters:  [4] iter: struct core::slice::iter::Iter<core::fmt::rt::Placeholder>
     */
    /* # 24#
     * size: 116
     * core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>::new
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     * parameters:  [4] iter: struct core::slice::iter::Iter<core::fmt::rt::Argument>
     */
    *(.text._ZN4core4iter8adapters9enumerate18Enumerate$LT$I$GT$3new*)

    /* # 79#
     * size: 116
     * <core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>> as core::iter::traits::iterator::Iterator>::next
     * return type: [8] struct core::option::Option<(usize, &core::fmt::rt::Argument)>
     * parameters:  [4] self: &mut core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     */
    /* # 79#
     * size: 116
     * <core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>> as core::iter::traits::iterator::Iterator>::next
     * return type: [8] struct core::option::Option<(usize, &core::fmt::rt::Placeholder)>
     * parameters:  [4] self: &mut core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     */
    *(.text._ZN110_$LT$core..iter..adapters..enumerate..Enumerate$LT$I$GT$$u20$as$u20$core..iter..traits..iterator..Iterator$GT$4next*)

    /* iter/traits/collect.rs */
    /* # 319#
     * size: 24
     * <core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>> as core::iter::traits::collect::IntoIterator>::into_iter
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     * parameters:  [4] self: struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Placeholder>>
     */
    /* # 319#
     * size: 24
     * <core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>> as core::iter::traits::collect::IntoIterator>::into_iter
     * return type: [12] struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     * parameters:  [4] self: struct core::iter::adapters::enumerate::Enumerate<core::slice::iter::Iter<core::fmt::rt::Argument>>
     */
    *(.text._ZN63_$LT$I$u20$as$u20$core..iter..traits..collect..IntoIterator$GT$9into_iter*)
} > RAM
