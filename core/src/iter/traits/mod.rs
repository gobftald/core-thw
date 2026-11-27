//# 2
mod collect;

//# 5
mod iterator;

//# 16
#[stable(feature = "rust1", since = "1.0.0")]
pub use self::{
    collect::IntoIterator,
    iterator::Iterator,
};