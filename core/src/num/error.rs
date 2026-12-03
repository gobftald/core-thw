//# 7
/// The error type returned when a checked integral type conversion fails.
#[stable(feature = "try_from", since = "1.34.0")]
#[derive(/*Debug,*/ Copy, Clone, PartialEq, Eq)]
pub struct TryFromIntError(pub(crate) ());

//# 'pub(crate) ()' prevents external crates (alloc, std, or user code) from constructing TryFromIntError(())
//# directly while allowing core::num and core::convert to construct it freely.
//#
//# pub(crate) struct TryFromIntError; (whole struct restricted)
//# - Can external crates write Result<u8, TryFromIntError>?
//#     - No! Compile error: TryFromIntError is private—callers couldn't even name the error type returned
//#     by u8::try_from(x)!
//# - Can external crates construct TryFromIntError(...)?
//#     - No
//# - Can core construct TryFromIntError(())?
//#     -Yes
//#
//# pub struct TryFromIntError; (unit struct with no fields)
//# - Can external crates write Result<u8, TryFromIntError>?
//#     - Yes
//# - Can external crates construct TryFromIntError(...)?
//#     - Yes! A fieldless pub struct Foo; automatically has a public constructor Foo everywhere.
//# - Can core construct TryFromIntError(())?
//#     - Yes
//#
//# pub struct TryFromIntError(pub(crate) ()); (public type, crate-private field)
//# - Can external crates write Result<u8, TryFromIntError>?
//#     - Yes — external callers can name TryFromIntError in match, .unwrap_err(), and function signatures.
//# - Can external crates construct TryFromIntError(...)?
//#     - No! Because field .0 is pub(crate), external crates get cannot initialize a tuple struct which contains
//#     private fields.
//# - Can core construct TryFromIntError(())?
//#     - Yes — any submodule inside core can write TryFromIntError(()).