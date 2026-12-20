.fmt : ALIGN(4)
{
    /* fmt/mod.rs */
        /* # 209#
         * size: 46
         * core::fmt::Write::write_fmt<core_test::fmt::UartWriter>
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &mut core_test::fmt::UartWriter
         * parameters:  [24] args: struct core::fmt::Arguments
         */
        *(.text._ZN4core3fmt5Write9write_fmt*)

        /* # 229#
         * size: 118
         * <&mut core_test::fmt::UartWriter as core::fmt::Write::write_fmt::SpecWriteFmt>::spec_write_fmt
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &mut core_test::fmt::UartWriter
         * parameters:  [24] args: struct core::fmt::Arguments
         */
        *(.text._ZN75_$LT$$RF$mut$u20$W$u20$as$u20$core..fmt..Write..write_fmt..SpecWriteFmt$GT$14spec_write_fmt*)

        /* # 581#
         * size: 10
         * core::fmt::Formatter::new
         * return type: [8] struct core::fmt::Formatter
         * parameters:  [8] write: struct &mut dyn core::fmt::Write
         */
        *(.text._ZN4core3fmt9Formatter3new*)

        /* # 703#
         * size: 86
         * core::fmt::Arguments::as_str
         * return type: [8] struct core::option::Option<&str>
         * parameters:  [4] self: &core::fmt::Arguments
         */
        *(.text._ZN4core3fmt9Arguments6as_str*)

        /* # 716#
         * size: 70
         * core::fmt::Arguments::as_statically_known_str
         * return type: [8] struct core::option::Option<&str>
         * parameters:  [4] self: &core::fmt::Arguments
         */
        *(.text._ZN4core3fmt9Arguments23as_statically_known_str*)

        /* # 1885#
         * size: 26
         * core::fmt::Formatter::write_str
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &mut core::fmt::Formatter
         * parameters:  [8] data: struct &str
         */
        *(.text._ZN4core3fmt9Formatter9write_str*)

        /* # 1914#
         * size: 114
         * core::fmt::Formatter::write_fmt                                          #
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &mut core::fmt::Formatter
         * parameters:  [24] fmt: struct core::fmt::Arguments
         */
        *(.text._ZN4core3fmt9Formatter9write_fmt*)

        /* # 2630
         * size: 24#
         * <core::fmt::Formatter as core::fmt::Write>::write_char
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &mut core::fmt::Formatter
         * parameters:  [4] c: char
         */
        *(.text._ZN57_$LT$core..fmt..Formatter$u20$as$u20$core..fmt..Write$GT$10write_char*)

        /* # 2657
         * size: 30#
         * core::fmt::ufmt::<impl core::fmt::Display for str>::fmt
         * (impl<T: PointeeSized + $tr> $tr for &T)
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &&str
         * parameters:  [4] f: &mut core::fmt::Formatter
         */
        *(.text._ZN44_$LT$$RF$T$u20$as$u20$core..fmt..Display$GT$3fmt*)

    /*fmt/rt.rs */
        /* # 164
         * size: 54#
         * core::fmt::rt::Argument::fmt
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: &core::fmt::rt::Argument
         * parameters:  [4] f: &mut core::fmt::Formatter
         */
        *(.text._ZN4core3fmt2rt8Argument3fmt*)

        /* # 194
         * size: 30#
         * called by core::panicking::panic_const::panic_const_add_overflow
         * core::fmt::rt::<impl core::fmt::Arguments>::new_const<1>
         * return type: [24] struct core::fmt::Arguments
         * parameters:  [4] pieces: &[&str; 1]
         */
        *(.text._ZN4core3fmt2rt38_$LT$impl$u20$core..fmt..Arguments$GT$9new_const*)

        /* # 209
         * size: 30#
         * core::fmt::rt::<impl core::fmt::Arguments>::new_v1<1, 0>                     #
         * return type: [24] struct core::fmt::Arguments
         * parameters:   [4] pieces: &[&str; 1]
         *               [4] args: &[core::fmt::rt::Argument; 0]
         */
        *(.text._ZN4core3fmt2rt38_$LT$impl$u20$core..fmt..Arguments$GT$6new_v1*)

    /*fmt/ufmt.rs */
        /* # 1450
         * size: 512#
         * core::fmt::ufmt::write
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [8] output: struct &mut dyn core::fmt::Write
         * parameters:  [24] args: struct core::fmt::Arguments
         */
        *(.text._ZN4core3fmt4ufmt5write*)

        /* # 2753
         * size: 32#
         * core::fmt::ufmt::<impl core::fmt::Display for str>::fmt
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [8] self: struct &str
         * parameters:  [4] f: &mut core::fmt::Formatter
         */
        *(.text._ZN4core3fmt4ufmt52_$LT$impl$u20$core..fmt..Display$u20$for$u20$str$GT$3fmt*)

        /* # 2774
         * size: 30#
         * core::fmt::ufmt::<impl core::fmt::Display for char>::fmt
         * return type: [1] struct core::result::Result<(), core::fmt::Error>
         * parameters:  [4] self: self: &char
         * parameters:  [4] f: &mut core::fmt::Formatter
         */
        *(.text._ZN4core3fmt4ufmt53_$LT$impl$u20$core..fmt..Display$u20$for$u20$char$GT$3fmt*)
} > RAM
