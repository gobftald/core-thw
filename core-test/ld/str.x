.str : ALIGN(4)
{
    /* # 141#
     * size: 20
     * core::str::<impl str>::len
     * return type: [4] usize
     * parameters:  [8] self: struct &str
     */
    *(.text._ZN4core3str21_$LT$impl$u20$str$GT$3len*)

    /* # 161#
     * size: 26
     * core::str::<impl str>::is_empty
     * return type: [1] bool
     * parameters:  [8] self: struct &str
     */
    *(.text._ZN4core3str21_$LT$impl$u20$str$GT$8is_empty*)
} > RAM