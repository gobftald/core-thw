//! Compiler intrinsics.
//!
//! The functions in this module are implementation details of `core` and should
//! not be used outside of the standard library. We generally provide access to
//! intrinsics via stable wrapper functions. Use these instead.
//!
//! These are the imports making intrinsics available to Rust code. The actual implementations live in the compiler.
//! Some of these intrinsics are lowered to MIR in <https://github.com/rust-lang/rust/blob/master/compiler/rustc_mir_transform/src/lower_intrinsics.rs>.
//! The remaining intrinsics are implemented for the LLVM backend in <https://github.com/rust-lang/rust/blob/master/compiler/rustc_codegen_ssa/src/mir/intrinsic.rs>
//! and <https://github.com/rust-lang/rust/blob/master/compiler/rustc_codegen_llvm/src/intrinsic.rs>,
//! and for const evaluation in <https://github.com/rust-lang/rust/blob/master/compiler/rustc_const_eval/src/interpret/intrinsics.rs>.

//# 48
#![unstable(
    feature = "core_intrinsics",
    reason = "intrinsics are unlikely to ever be stabilized, instead \
                      they should be used through stabilized interfaces \
                      in the rest of the standard library",
    issue = "none"
)]

//# 58
use crate::marker::DiscriminantKind;

//# 2182
/// Returns the value of the discriminant for the variant in 'v';
/// if `T` has no discriminant, returns `0`.
///
/// Note that, unlike most intrinsics, this is safe to call;
/// it does not require an `unsafe` block.
/// Therefore, implementations must not require the user to uphold
/// any safety invariants.
///
/// The stabilized version of this intrinsic is [`core::mem::discriminant`].
/// 
//# Otherwise rustc rejects const fn intrinsics that aren't marked const-stable.
#[rustc_intrinsic_const_stable_indirect]
//# Discriminant_value is guaranteed never to unwind, so rustc's intrinsic signature
//# checker requires this. Discriminant_value is guaranteed never to unwind because
//# it lowers directly to a single MIR Discriminant read — a pure, infallible memory
//# or register load with no panic paths.
#[rustc_nounwind]
#[rustc_intrinsic]
//# 2194
pub const fn discriminant_value<T>(v: &T) -> <T as DiscriminantKind>::Discriminant;