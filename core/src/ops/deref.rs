//# 1
use crate::marker::PointeeSized;

//# 385
/// Indicates that a struct can be used as a method receiver, without the
/// `arbitrary_self_types` feature. This is implemented by stdlib pointer types like `Box<T>`,
/// `Rc<T>`, `&T`, and `Pin<P>`.
///
/// This trait will shortly be removed and replaced with a more generic
/// facility based around the current "arbitrary self types" unstable feature.
/// That new facility will use the replacement trait above called `Receiver`
/// which is why this is now named `LegacyReceiver`.
#[lang = "legacy_receiver"]
#[unstable(feature = "legacy_receiver_trait", issue = "none")]
#[doc(hidden)]
//# 396
pub trait LegacyReceiver: PointeeSized {
    // Empty.

    //# The need for LegacyReceiver was triggered first when define 'fn clone(&self)' and
    //# 'fn clone_from(&mut self, source: &Self)' in 'pub const trait Clone: Sized'
    //# At that moment there were only 3 methods in the actual stage of core implementation:
    //# 'pub const fn unwrap_or' and the 2 mentioned before. But 'fn unwrap_or(self, default: T)
    //# did not complain for legacy_receiver` lang_item'. <- self (by value) is ok for calling
    //# method, it does not need  LegacyReceiver
    //#
    //# Here are the three concrete compiler problems that appear the moment you stop passing self
    //# by value and pass a wrapper type instead:
    //# - Dynamic Dispatch (dyn Trait) Vtable Layout
    //# When you turn a concrete type into a trait object (&dyn MyTrait, Box<dyn MyTrait>,
    //# Pin<&mut dyn MyTrait>), the compiler splits the receiver into a fat pointer (data_ptr,
    //# vtable_ptr).
    //#     - With self by value: dyn Trait is unsized (!Sized), so fn foo(self) cannot even be
    //#     called on dyn Trait without a wrapper. There is no fat-pointer splitting or vtable thunk
    //#     to generate.
    //#     - With wrapper receivers (&self, Box<Self>, etc.): rustc must know how to extract the raw
    //#     data address from the wrapper to pass to the vtable function pointer, and how to re-wrap
    //#     it. LegacyReceiver restricts wrappers to pointer types whose layout rustc knows how to
    //#     handle in vtable shims.
    //# - Borrowing and Auto-Ref Safety During Method Calls
    //# When you write x.method(), rustc automatically inserts borrows (&x, &mut x) or dereferences (*x)
    //# to match the method's self signature.
    //#     - With self by value: x is simply moved (or copied if Copy) directly into the function. No 
    //#     hidden reference or smart-pointer construction occurs.
    //#     - With wrapper receivers: If arbitrary types could be self receivers without restriction,
    //#     rustc's auto-deref method lookup would have to search through arbitrary user Deref conversions
    //#     and potentially ambiguous receiver chains on every .method() call in the language.
    //# - Type-System Coherence & Coherence Guarantees
    //#     - With self by value: Every type T is trivially T—there is only one way to pass T by value.
    //#     - With wrapper receivers: A type T can be wrapped in &T, &mut T, Box<T>, Rc<T>, Arc<T>,
    //#     Pin<&mut T>, etc. LegacyReceiver acts as an explicit allowlist of wrapper types that are
    //#     permitted to act as method receivers on T, keeping method resolution predictable and preventing
    //#     user types from accidentally hijacking self semantics.
    //# 

}

//# 400
#[unstable(feature = "legacy_receiver_trait", issue = "none")]
impl<T: PointeeSized> LegacyReceiver for &T {}

//# 403
#[unstable(feature = "legacy_receiver_trait", issue = "none")]
impl<T: PointeeSized> LegacyReceiver for &mut T {}

//# why we don't need 'impl PointeeSized for &T and for &mut T (as any supertraits need)
//# - Compiler-Synthesized Lang Traits: Just like Sized, PointeeSized (#[lang = "pointee_sized"])
//# is a built-in compiler lang trait. rustc automatically grants PointeeSized to all valid pointee
//# types—including &T and &mut T (which are actually Sized, and therefore automatically satisfy
//# Sized > MetaSized > PointeeSized).
//# - Manual impl Is Forbidden: Because rustc auto-implements PointeeSized, MetaSized, and Sized,
//# trying to write impl<T> PointeeSized for &T {} manually is a compile error (error[E0322]:
//# explicit impls for the PointeeSized trait are not permitted).
//# - What : PointeeSized on LegacyReceiver Actually Does:
//#     - Writing pub trait LegacyReceiver: PointeeSized means "any type implementing LegacyReceiver
//#     is allowed to be unsized (!Sized)—it does not have the default Self: Sized requirement."
//#     - Inside impl<T: PointeeSized> LegacyReceiver for &T {}, the bound T: PointeeSized applies
//#     to the inner target T (so &str, &[u8], &dyn Trait, and &extern_type all work), while the outer
//#     &T itself is a fixed-size pointer (4 bytes on Xtensa, 8 bytes on 64-bit) that rustc already
//#     knows is Sized (and thus PointeeSized).
