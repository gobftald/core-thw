.option : ALIGN(4)
{
    /* # 629#
     * size: 14
     * core::option::Option<&str>::is_some
     * return type: [1] bool
     * parameters:  [4] self: &core::option::Option<&str>
     */
    *(.text._ZN4core6option15Option$LT$T$GT$7is_some*)

    /* # 2654#
     * size: 30
     * <core::option::Option<&core::fmt::rt::Placeholder> as core::ops::try_trait::Try>::branch
     * return type: [4] struct core::ops::control_flow::ControlFlow<core::option::Option<core::convert::Infallible>, &core::fmt::rt::Placeholder>
     * parameters:  [4] self: struct core::option::Option<&core::fmt::rt::Placeholder>
     */
    /* # 2654#
     * size: 30
     * <core::option::Option<&core::fmt::rt::Argument> as core::ops::try_trait::Try>::branch
     * return type: [4] struct core::ops::control_flow::ControlFlow<core::option::Option<core::convert::Infallible>, &core::fmt::rt::Argument>
     * parameters:  [4] self: struct core::option::Option<&core::fmt::rt::Argument>     
     */
    *(.text._ZN75_$LT$core..option..Option$LT$T$GT$$u20$as$u20$core..ops..try_trait..Try$GT$6branch*)

    /* # 2668#
     * size: 8
     * <core::option::Option<(usize, &core::fmt::rt::Placeholder)> as core::ops::try_trait::FromResidual<core::option::Option<core::convert::Infallible>>>::from_residual
     * return type: [8] struct core::option::Option<(usize, &core::fmt::rt::Placeholder)>
     * parameters:  [0] struct core::option::Option<core::convert::Infallible>
     */
    /* # 2668#
     * size: 8
     * <core::option::Option<(usize, &core::fmt::rt::Argument)> as core::ops::try_trait::FromResidual<core::option::Option<core::convert::Infallible>>>::from_residual
     * return type: [8] struct core::option::Option<(usize, &core::fmt::rt::Argument)>
     * parameters:  [0] struct core::option::Option<core::convert::Infallible>
     */
    *(.text._ZN145_$LT$core..option..Option$LT$T$GT$$u20$as$u20$core..ops..try_trait..FromResidual$LT$core..option..Option$LT$core..convert..Infallible$GT$$GT$$GT$13from_residual*)
} > RAM