.test_lib : ALIGN(4)
{
    /* fmt.rs */
    /* # 8#
     * size: 38
     * <core_test::fmt::UartWriter as core::fmt::Write>::write_str
     * return type: [1] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &mut core_test::fmt::UartWriter
     * parameters:  [8] s: struct &str
     */
    *(.text._ZN63_$LT$core_test..fmt..UartWriter$u20$as$u20$core..fmt..Write$GT$9write_str*)

    /* # 14#
     * size: 28
     * <core_test::fmt::UartWriter as core::fmt::Write>::write_char
     * return type: [1] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &mut core_test::fmt::UartWriter
     * parameters:  [4] c: char
     */
    *(.text._ZN63_$LT$core_test..fmt..UartWriter$u20$as$u20$core..fmt..Write$GT$10write_char*)

    /* # 34#
     * size: 22
     * <char as core_test::fmt::UartPrint>::uart_fmt
     * return type: [1] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &char
     * parameters:  [4] f: &mut core::fmt::Formatter
     */
    *(.text._ZN50_$LT$char$u20$as$u20$core_test..fmt..UartPrint$GT$8uart_fmt*)
    
    /* # 34#
     * size: 22
     * <&str as core_test::fmt::UartPrint>::uart_fmt
     * return type: [1] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &&str
     * parameters:  [4] f: &mut core::fmt::Formatter
     */
    *(.text._ZN53_$LT$$RF$str$u20$as$u20$core_test..fmt..UartPrint$GT$8uart_fmt*)

    /* # 50#
     * size: 22
     * <core::panic::panic_info::PanicMessage as core_test::fmt::UartPrint>::uart_fmt
     * return type: [1] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &core::panic::panic_info::PanicMessage
     * parameters:  [4] f: &mut core::fmt::Formatter
     */
    *(.text._ZN47_$LT$T$u20$as$u20$core_test..fmt..UartPrint$GT$8uart_fmt*)

    /* # 57
     * size: 52#
     * core_test::fmt::_uart_print<char>
     * parameters:  [4] val: &char
     */
    /* # 57
     * size: 52#
     * core_test::fmt::_uart_print<&str>
     * parameters:  [4] val: &&str
     */
    /* # 57#
     * size: 52
     * core_test::fmt::_uart_print<core::panic::panic_info::PanicMessage>
     * parameters:  [4] val: &core::panic::panic_info::PanicMessage
     */
    *(.text._ZN9core_test3fmt11_uart_print*)

    /* uart.rs */
    /* # 10#
     * size: 20
     * core_test::uart::uart_putc
     * parameters:  [1] byte: u8
     */
    *(.text._ZN9core_test4uart9uart_putc*)

    /* # 21#
     * size: 70
     * core_test::uart::uart_puts
     * parameters:  [8] s: struct &str
     */
    *(.text._ZN9core_test4uart9uart_puts*)

    /* panic.rs */
    /* # 19#
     * size: 52
     * core_test::panic::panic_handler
     * parameters:  [4] info: &core::panic::panic_info::PanicInfo
     */
    *(.text._RNvCs65a0l7MSzVK_7___rustc17rust_begin_unwind)
} > RAM
