//! Manually manage memory through raw pointers.

//# 400
#![stable(feature = "rust1", since = "1.0.0")]

//# 404
use crate::cmp::Ordering;

//# 406
use crate::marker::PointeeSized;
use crate::mem;

//# 409
use crate::{hash, intrinsics};

//# 415
mod metadata;
#[unstable(feature = "ptr_metadata", issue = "81513")]
pub use metadata::{Pointee, metadata, from_raw_parts};

//# 419
mod non_null;
//# 420
#[stable(feature = "nonnull", since = "1.25.0")]
pub use non_null::NonNull;

//# 427
mod const_ptr;
mod mut_ptr;

//# 862
// Creates a pointer with the given address and no [provenance][crate::ptr#provenance].
///
/// This is equivalent to `ptr::null().with_addr(addr)`.
///
/// Without provenance, this pointer is not associated with any actual allocation. Such a
/// no-provenance pointer may be used for zero-sized memory accesses (if suitably aligned), but
/// non-zero-sized memory accesses with a no-provenance pointer are UB. No-provenance pointers are
/// little more than a `usize` address in disguise.
///
/// This is different from `addr as *const T`, which creates a pointer that picks up a previously
/// exposed provenance. See [`with_exposed_provenance`] for more details on that operation.
///
/// This is a [Strict Provenance][crate::ptr#strict-provenance] API.
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
//# 879
pub const fn without_provenance<T>(addr: usize) -> *const T {
    without_provenance_mut(addr)
}

//# 900
/// Creates a pointer with the given address and no [provenance][crate::ptr#provenance].
///
/// This is equivalent to `ptr::null_mut().with_addr(addr)`.
///
/// Without provenance, this pointer is not associated with any actual allocation. Such a
/// no-provenance pointer may be used for zero-sized memory accesses (if suitably aligned), but
/// non-zero-sized memory accesses with a no-provenance pointer are UB. No-provenance pointers are
/// little more than a `usize` address in disguise.
///
/// This is different from `addr as *mut T`, which creates a pointer that picks up a previously
/// exposed provenance. See [`with_exposed_provenance_mut`] for more details on that operation.
///
/// This is a [Strict Provenance][crate::ptr#strict-provenance] API.
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
#[allow(integer_to_ptr_transmutes)] // Expected semantics here.
//# 918
pub const fn without_provenance_mut<T>(addr: usize) -> *mut T {
    // An int-to-pointer transmute currently has exactly the intended semantics: it creates a
    // pointer without provenance. Note that this is *not* a stable guarantee about transmute
    // semantics, it relies on sysroot crates having special status.
    // SAFETY: every valid integer is also a valid pointer (as long as you don't dereference that
    // pointer).
    unsafe { mem::transmute(addr) }
}

//# 713
/// Executes the destructor (if any) of the pointed-to value.
///
/// This is almost the same as calling [`ptr::read`] and discarding
/// the result, but has the following advantages:
//#
//# That comment isn't claiming ptr::read and drop_in_place do the exact same steps internally, it's comparing
//# their observable external effect on a valid T: Sized value in memory (both leave the memory slot logically
//# uninitialized and execute T's destructor), and then immediately listing the exact ways drop_in_place goes
//# beyond ptr::read!
//# - What let _ = ptr::read(to_drop); Actually Does (for T: Sized)
//#     - ptr::read(to_drop) bitwise-copies T out of *to_drop onto the stack into a temporary _, leaving *to_drop
//#     uninitialized.
//#     - When that temporary _ immediately goes out of scope at ;, the compiler automatically
//#     - runs drop_in_place on _!
//#     - So for a normal Sized, Unpin struct, let _ = ptr::read(to_drop); produces the same logical outcome
//#     - (destructor runs, original memory slot is now uninitialized), except it wasted a stack copy.
//# - All the Extra Things drop_in_place Does That ptr::read Cannot:
//#     - Works on unsized / PointeeSized types ([T], dyn Trait, extern type): ptr::read requires T: Sized,
//#     whereas drop_in_place destroys slices element-by-element and dispatches through dyn Trait vtables.
//#     - Destroys in place without copying bytes: ptr::read copies size_of::<T>() bytes onto the stack, which
//#     is slow for huge structs and illegal (UB) for pinned / self-referential types (Pin), whereas drop_in_place
//#     mutates/destroys at the original address.
//#     - Partial drop on panic (exception safety): If dropping field 1 of a struct panics, drop_in_place still
//#     drops field 2 in place; if you had moved the whole struct onto the stack with ptr::read, you'd have to move
//#     remaining fields back or lose the original addresses.
//# These additional //# comments above are a bit more elaborate than the three * below
//#
// FIXME: say something more useful than "almost the same"?
// There are open questions here: `read` requires the value to be fully valid, e.g. if `T` is a
// `bool` it must be 0 or 1, if it is a reference then it must be dereferenceable. `drop_in_place`
// only requires that `*to_drop` be "valid for dropping" and we have not defined what that means. In
// Miri it currently (May 2024) requires nothing at all for types without drop glue.
///
/// * It is *required* to use `drop_in_place` to drop unsized types like
///   trait objects, because they can't be read out onto the stack and
///   dropped normally.
///
/// * It is friendlier to the optimizer to do this over [`ptr::read`] when
///   dropping manually allocated memory (e.g., in the implementations of
///   `Box`/`Rc`/`Vec`), as the compiler doesn't need to prove that it's
///   sound to elide the copy.
///
/// * It can be used to drop [pinned] data when `T` is not `repr(packed)`
///   (pinned data must not be moved before it is dropped).
///
/// Unaligned values cannot be dropped in place, they must be copied to an aligned
/// location first using [`ptr::read_unaligned`]. For packed structs, this move is
/// done automatically by the compiler. This means the fields of packed structs
/// are not dropped in-place.
///
/// [`ptr::read`]: self::read
/// [`ptr::read_unaligned`]: self::read_unaligned
/// [pinned]: crate::pin
///
/// # Safety
///
/// Behavior is undefined if any of the following conditions are violated:
///
/// * `to_drop` must be [valid] for both reads and writes.
///
/// * `to_drop` must be properly aligned, even if `T` has size 0.
///
/// * `to_drop` must be nonnull, even if `T` has size 0.
///
/// * The value `to_drop` points to must be valid for dropping, which may mean
///   it must uphold additional invariants. These invariants depend on the type
///   of the value being dropped. For instance, when dropping a Box, the box's
///   pointer to the heap must be valid.
///
/// * While `drop_in_place` is executing, the only way to access parts of
///   `to_drop` is through the `&mut self` references supplied to the
///   `Drop::drop` methods that `drop_in_place` invokes.
///
/// Additionally, if `T` is not [`Copy`], using the pointed-to value after
/// calling `drop_in_place` can cause undefined behavior. Note that `*to_drop =
/// foo` counts as a use because it will cause the value to be dropped
/// again. [`write()`] can be used to overwrite data without causing it to be
/// dropped.
///
/// [valid]: self#safety
///
/// # Examples
///
/// Manually remove the last item from a vector:
///
/// ```
/// use std::ptr;
/// use std::rc::Rc;
///
/// let last = Rc::new(1);
/// let weak = Rc::downgrade(&last);
///
/// let mut v = vec![Rc::new(0), last];
///
/// unsafe {
///     // Get a raw pointer to the last element in `v`.
///     let ptr = &mut v[1] as *mut _;
///     // Shorten `v` to prevent the last item from being dropped. We do that first,
///     // to prevent issues if the `drop_in_place` below panics.
///     v.set_len(1);
///     // Without a call `drop_in_place`, the last item would never be dropped,
///     // and the memory it manages would be leaked.
///     ptr::drop_in_place(ptr);
/// }
///
/// assert_eq!(v, &[0.into()]);
///
/// // Ensure that the last item was dropped.
/// assert!(weak.upgrade().is_none());
/// ```
#[stable(feature = "drop_in_place", since = "1.8.0")]
#[lang = "drop_in_place"]
#[allow(unconditional_recursion)]
#[rustc_diagnostic_item = "ptr_drop_in_place"]
//# 804
pub unsafe fn drop_in_place<T: PointeeSized>(to_drop: *mut T) {
    // Code here does not matter - this is replaced by the
    // real drop glue by the compiler.

    // SAFETY: see comment above
    unsafe { drop_in_place(to_drop) }

    //# Why core Needs a Function Item at All:
    //# - Rust exposes core::ptr::drop_in_place<T: PointeeSized>(to_drop: *mut T) as a normal public unsafe
    //# fn in the core::ptr API so users can call it and take function pointers to it
    //# (drop_in_place::<MyStruct> as unsafe fn(*mut MyStruct)).
    //# - However, arbitrary recursive field-by-field destruction for every possible struct, enum, tuple,
    //# array, slice [T], and dyn Trait vtable cannot be expressed in normal Rust syntax without reflection.
    //#
    //# What rustc Actually Does When Compiling drop_in_place::<T>:
    //# - When rustc sees #[lang = "drop_in_place"], it registers the function's signature, generics
    //# (<T: ?PointeeSized>), and attributes.
    //# - Whenever any code calls drop_in_place::<ConcreteType>(ptr), rustc's MIR shim builder ignores the
    //# recursive Rust body completely and synthesizes custom MIR for ConcreteType:
    //#     - Calls <ConcreteType as Drop>::drop(&mut *ptr) (if ConcreteType implements Drop)!!!!!
    //#     So as a quick defintion: drop_in_place simple calls fn drops (if it needs recursively) for non Copy
    //#     types which implements drop(&mut *ptr)
    //#     - Emits Drop terminators for each field/variant/element of ConcreteType.
    //#     - Returns (return;) — never executing the dummy drop_in_place(to_drop) self-call!
    //#
    //# Why Factory core Chose a Self-Call Instead of loop {}:
    //# - Writing unsafe { drop_in_place(to_drop) } type-checks cleanly for any T: ?PoninteeSized without
    //# needing #[lang = "panic"] or intrinsics::abort() inside core::ptr, and #[allow(unconditional_recursion)]
    //# silences the compiler's recursion lint.
    //#
    //# Why is the signature of 'fn drop(&mut *ptr)':
    //# - Because Drop::drop is a safe trait method (fn drop(&mut self)) implemented by normal safe Rust users —
    //# if Drop::drop took self: *mut Self instead of &mut self, every single impl Drop in safe Rust would
    //# require unsafe { (*self).field } just to read or mutate its own fields, and you could never write 
    //# self.close() or self.field = 0 in safe Rust!
    //# - Drop::drop(&mut self) (self is *ptr) takes &mut self (rather than self by value) so that after your
    //# custom Drop::drop finishes running, the value's fields remain alive in place for drop_in_place to
    //# recursively drop them automatically—without you having to manually drop every field inside Drop::drop,
    //# and without causing infinite recursion!
    //# - Taking self by value requires Self: Sized, which would prevent implementing Drop for unsized structs
    //# (like custom DSTs with a trailing [T] slice). Taking &mut self works seamlessly for ?Sized types.
    //# - Passing &mut *ptr passes only a pointer in a register—never moving/copying T's bytes onto Drop::drop's
    //# stack frame.
}

//# 1133
/// Forms a raw slice from a pointer and a length.
///
/// The `len` argument is the number of **elements**, not the number of bytes.
///
/// This function is safe, but actually using the return value is unsafe.
/// See the documentation of [`slice::from_raw_parts`] for slice safety requirements.
///
/// [`slice::from_raw_parts`]: crate::slice::from_raw_parts
///
/// # Examples
///
/// ```rust
/// use std::ptr;
///
/// // create a slice pointer when starting out with a pointer to the first element
/// let x = [5, 6, 7];
/// let raw_pointer = x.as_ptr();
/// let slice = ptr::slice_from_raw_parts(raw_pointer, 3);
/// assert_eq!(unsafe { &*slice }[2], 7);
/// ```
///
/// You must ensure that the pointer is valid and not null before dereferencing
/// the raw slice. A slice reference must never have a null pointer, even if it's empty.
///
/// ```rust,should_panic
/// use std::ptr;
/// let danger: *const [u8] = ptr::slice_from_raw_parts(ptr::null(), 0);
/// unsafe {
///     danger.as_ref().expect("references must not be null");
/// }
/// ```
#[inline]
#[stable(feature = "slice_from_raw_parts", since = "1.42.0")]
#[rustc_const_stable(feature = "const_slice_from_raw_parts", since = "1.64.0")]
#[rustc_diagnostic_item = "ptr_slice_from_raw_parts"]
//# 1168
pub const fn slice_from_raw_parts<T>(data: *const T, len: usize) -> *const [T] {
    from_raw_parts(data, len)
}

//# 2395
/// Compares raw pointers for equality.
///
/// This is the same as using the `==` operator, but less generic:
/// the arguments have to be `*const T` raw pointers,
/// not anything that implements `PartialEq`.
///
/// This can be used to compare `&T` references (which coerce to `*const T` implicitly)
/// by their address rather than comparing the values they point to
/// (which is what the `PartialEq for &T` implementation does).
///
/// When comparing wide pointers, both the address and the metadata are tested for equality.
/// However, note that comparing trait object pointers (`*const dyn Trait`) is unreliable: pointers
/// to values of the same underlying type can compare inequal (because vtables are duplicated in
/// multiple codegen units), and pointers to values of *different* underlying type can compare equal
/// (since identical vtables can be deduplicated within a codegen unit).
///
/// # Examples
///
/// ```
/// use std::ptr;
///
/// let five = 5;
/// let other_five = 5;
/// let five_ref = &five;
/// let same_five_ref = &five;
/// let other_five_ref = &other_five;
///
/// assert!(five_ref == same_five_ref);
/// assert!(ptr::eq(five_ref, same_five_ref));
///
/// assert!(five_ref == other_five_ref);
/// assert!(!ptr::eq(five_ref, other_five_ref));
/// ```
///
/// Slices are also compared by their length (fat pointers):
///
/// ```
/// let a = [1, 2, 3];
/// assert!(std::ptr::eq(&a[..3], &a[..3]));
/// assert!(!std::ptr::eq(&a[..2], &a[..3]));
/// assert!(!std::ptr::eq(&a[0..2], &a[1..3]));
/// ```
#[stable(feature = "ptr_eq", since = "1.17.0")]
#[inline(always)]
#[must_use = "pointer comparison produces a value"]
#[rustc_diagnostic_item = "ptr_eq"]
#[allow(ambiguous_wide_pointer_comparisons)] // it's actually clear here
//# 2442
pub fn eq<T: PointeeSized>(a: *const T, b: *const T) -> bool {
    a == b
}

//# 2523
/// Hash a raw pointer.
///
/// This can be used to hash a `&T` reference (which coerces to `*const T` implicitly)
/// by its address rather than the value it points to
/// (which is what the `Hash for &T` implementation does).
///
/// # Examples
///
/// ```
/// use std::hash::{DefaultHasher, Hash, Hasher};
/// use std::ptr;
///
/// let five = 5;
/// let five_ref = &five;
///
/// let mut hasher = DefaultHasher::new();
/// ptr::hash(five_ref, &mut hasher);
/// let actual = hasher.finish();
///
/// let mut hasher = DefaultHasher::new();
/// (five_ref as *const i32).hash(&mut hasher);
/// let expected = hasher.finish();
///
/// assert_eq!(actual, expected);
/// ```
#[stable(feature = "ptr_hash", since = "1.35.0")]
//# 2549
pub fn hash<T: PointeeSized, S: hash::Hasher>(hashee: *const T, into: &mut S) {
    use crate::hash::Hash;
    hashee.hash(into);
}
