//! Panic support in the standard library.

//# 3
#![stable(feature = "core_panic_info", since = "1.41.0")]

//# 5
mod location;
mod panic_info;

//# 9
#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use self::location::Location;
//# 11
#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use self::panic_info::PanicInfo;