.panic : ALIGN(4)
{
    /* panic/location.rs */
    /* # 146#
     * size: 10
     * core::panic::location::Location::caller
     * return type: [8] &core::panic::location::Location
     */
    *(.text._ZN4core5panic8location8Location6caller*)

    /* panic/panic_info.rs */
    /* # 34#
     * size: 30
     * core::panic::panic_info::PanicInfo::new 
     * return type: [12] struct core::panic::panic_info::PanicInfo
     * parameters:  [4] message: &core::fmt::Arguments
     * parameters:  [4] location: &core::panic::location::Location
     * parameters:  [1] can_unwind: bool
     * parameters:  [1] force_no_backtrace: bool
     */
    *(.text._ZN4core5panic10panic_info9PanicInfo3new*)

    /* # 61#
     * size: 10
     * core::panic::panic_info::PanicInfo::message
     * return type: [4] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &core::panic::panic_info::PanicMessage
     */
    *(.text._ZN4core5panic10panic_info9PanicInfo7message*)

    /* # 187#
     * size: 56
     * <core::panic::panic_info::PanicMessage as core::fmt::Debug>::fmt
     * return type: [12] struct core::result::Result<(), core::fmt::Error>
     * parameters:  [4] self: &core::panic::panic_info::PanicMessage
     * parameters:  [4] formatter: &mut core::fmt::Formatter
     */
    *(.text._ZN74_$LT$core..panic..panic_info..PanicMessage$u20$as$u20$core..fmt..Debug$GT$3fmt*)
} > RAM