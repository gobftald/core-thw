//! Overloadable operators.
//!
//! Implementing these traits allows you to overload certain operators.

//# 139
#![stable(feature = "rust1", since = "1.0.0")]

//# 141
mod arith;
//# 143
mod bit;
//# 144
mod control_flow;
//# 146
mod deref;
//# 148
mod function;
mod index;
//# 151
mod range;
//# 153
mod unsize;

//# 155
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::arith::{Add, Div, Mul, Neg, Rem, Sub};
//# 157
#[stable(feature = "op_assign_traits", since = "1.8.0")]
pub use self::arith::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};

//# 161
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::bit::{BitAnd, BitOr, BitXor, Not, Shl, Shr};

//# 163
#[stable(feature = "op_assign_traits", since = "1.8.0")]
pub use self::bit::{BitAndAssign, BitOrAssign, BitXorAssign, ShlAssign, ShrAssign};
//# 165
#[stable(feature = "control_flow_enum_type", since = "1.55.0")]
pub use self::control_flow::ControlFlow;

//# 171
#[unstable(feature = "legacy_receiver_trait", issue = "none")]
pub use self::deref::LegacyReceiver;
//# 175
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::deref::{Deref, DerefMut};
//# 179
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::function::{Fn, FnMut, FnOnce};
//# 181
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::index::{Index, IndexMut};
//# 190
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::range::{Range, RangeFrom};
//# 199
#[unstable(feature = "coerce_unsized", issue = "18598")]
pub use self::unsize::CoerceUnsized;
//# 201
#[unstable(feature = "dispatch_from_dyn", issue = "none")]
pub use self::unsize::DispatchFromDyn;
