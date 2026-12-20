.main : ALIGN(4)
{
    /* main
     * size: 20*
     * return type: [4] i32
     */
    *(.text.main)

    /* option::inner_panic
     * size: 58
     */
    *(.text._ZN6option11inner_panic*)

    /* option::test_unwind
     * size: 42
     */
    *(.text._ZN6option11test_unwind*)

    /* <Guard as core::ops::drop::Drop>::drop
     * size: 56
     * parameters:  [4] self: &mut option::Guard
     */
    *(.text._ZN55_$LT$option..Guard$u20$as$u20$core..ops..drop..Drop$GT$4drop*)
} > RAM