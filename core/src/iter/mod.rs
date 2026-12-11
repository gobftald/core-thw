//# 356
#![stable(feature = "rust1", since = "1.0.0")]

//# 413
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::adapters::{Enumerate, Rev};

//# 453
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::traits::Iterator;

//# 462
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::traits::{IntoIterator, DoubleEndedIterator};

//# 467
mod adapters;
mod range;

//# 470
mod traits;