.panicking : ALIGN(4)
{
    /* # 55#
     * size: 50
     * core::panicking::panic_fmt
     * parameters:  [4] fmt: struct core::fmt::Arguments
     */
    *(.text._ZN4core9panicking9panic_fmt*)

    /* # 168#
     * size: 38
     * # 188
     * core::panicking::panic_const::panic_const_add_overflow */
    *(.text._ZN4core9panicking11panic_const24panic_const_add_overflow*)
} > RAM
