//! Various traits used to restrict intrinsics to not-completely-wrong types.

//# 3
use crate::marker::PointeeSized;

/// Types with a built-in dereference operator in runtime MIR,
/// aka references and raw pointers.
///
/// # Safety
/// Must actually *be* such a type.
//# 10
pub unsafe trait BuiltinDeref: Sized {
    type Pointee: PointeeSized;
}

//# 14
unsafe impl<T: PointeeSized> BuiltinDeref for &mut T {
    type Pointee = T;
}
//$ 17
unsafe impl<T: PointeeSized> BuiltinDeref for &T {
    type Pointee = T;
}
//# 20
unsafe impl<T: PointeeSized> BuiltinDeref for *mut T {
    type Pointee = T;
}
//# 23
unsafe impl<T: PointeeSized> BuiltinDeref for *const T {
    type Pointee = T;
}

//# BuiltinDeref (above) and ChangePointee (next) are internal compiler-magic traits
//# that rustc uses to power built-in pointer/reference operations—specifically
//# core::ptr::NonNull / Unique / Box dereferencing and replacing the target type T
//# inside a fat pointer (*const T → *const U) while keeping its metadata (like slice
//# length or dyn Trait vtable) intact.
//#
//# `BuiltinDeref` marks built-in pointer-like types (`&T`, `&mut T`, `*const T`,
//# `*mut T`, `NonNull<T>`, `Unique<T>`, `Box<T>`) whose underlying pointee
//# (`type Target: Sized`) can be directly projected by compiler intrinsics and
//# built-in deref logic without invoking user-defined `Deref` impls.
//#
//# ChangePointee<U: ?Sized> - computes the resulting pointer type (type Output) when
//# changing the pointee type of a pointer/reference from T to U while preserving its
//# Pointee::Metadata (for example, turning *const [u8] into *const str or *const [T]
//# into *const () via ptr.cast::<U>()). 

//# 27
pub trait ChangePointee<U: PointeeSized>: BuiltinDeref {
    type Output;
}
//# 30
impl<'a, T: PointeeSized + 'a, U: PointeeSized + 'a> ChangePointee<U> for &'a mut T {
    type Output = &'a mut U;
}
//# 33
impl<'a, T: PointeeSized + 'a, U: PointeeSized + 'a> ChangePointee<U> for &'a T {
    type Output = &'a U;
}
//# 36
impl<T: PointeeSized, U: PointeeSized> ChangePointee<U> for *mut T {
    type Output = *mut U;
}
//# 39
impl<T: PointeeSized, U: PointeeSized> ChangePointee<U> for *const T {
    type Output = *const U;
}
