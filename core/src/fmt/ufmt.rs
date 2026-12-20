use crate::ptr::NonNull;

use super::{Arguments, Debug, Display, Formatter, PhantomData, Pointer, PointeeSized, Result, Write};
use super::rt::{Argument, ArgumentType, argument_new};

// We implement/hack simplified formatting here instead of their original places.
// We show the line numbers and the module of the original implementation.

//# 1418 in fmt/mod.rs
/// Takes an output stream and an `Arguments` struct that can be precompiled with
/// the `format_args!` macro.
///
/// The arguments will be formatted according to the specified format string
/// into the output stream provided.
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// use std::fmt;
///
/// let mut output = String::new();
/// fmt::write(&mut output, format_args!("Hello {}!", "world"))
///     .expect("Error occurred while trying to write in String");
/// assert_eq!(output, "Hello world!");
/// ```
///
/// Please note that using [`write!`] might be preferable. Example:
///
/// ```
/// use std::fmt::Write;
///
/// let mut output = String::new();
/// write!(&mut output, "Hello {}!", "world")
///     .expect("Error occurred while trying to write in String");
/// assert_eq!(output, "Hello world!");
/// ```
///
/// [`write!`]: crate::write!
#[stable(feature = "rust1", since = "1.0.0")]
//# 1450 in fmt/mod.rs
pub fn write(output: &mut dyn Write, args: Arguments<'_>) -> Result {
    let mut formatter = Formatter::new(output);
    let mut idx = 0;

    match args.fmt {
        None => {
            for (i, arg) in args.args.iter().enumerate() {
                // SAFETY: fmt and args.pieces come from the same Arguments,
                // which guarantees the indexes are always within bounds.
                let piece = unsafe { args.pieces.get_unchecked(i) };
                if !piece.is_empty() {
                    let _ = formatter.buf.write_str(*piece);
                }

                // SAFETY: There are no formatting parameters and hence no
                // count arguments.
                unsafe {
                    let _ = arg.fmt(&mut formatter);
                }
                idx += 1;
            }
        }
        Some(fmt) => {
            for (i, arg) in fmt.iter().enumerate() {
                // SAFETY: fmt and args.pieces come from the same Arguments,
                // which guarantees the indexes are always within bounds.
                let piece = unsafe { args.pieces.get_unchecked(i) };
                if !piece.is_empty() {
                    let _ = formatter.buf.write_str(piece);
                }
                unsafe {
                    let _ = args.args.get_unchecked(arg.position).fmt(&mut formatter);
                };
                idx += 1;
            }
        }
    }

    // There can be only one trailing string piece left.
    //# A format string with N placeholders has up to N + 1 static text pieces —
    //# one before each placeholder, plus one trailing piece after the last placeholder
    //# (for example, in "x = {}, y = {}!", args.args has length 2 ([x, y]), while
    //# args.pieces has length 3 (["x = ", ", y = ", "!"]), so the for loop over the 2
    //# arguments only prints pieces 0 and 1, leaving the trailing "!" at index 2
    //# (args.args.len()) to be printed after the loop)!
    if let Some(piece) = args.pieces.get(idx) {
        let _ = formatter.buf.write_str(*piece);
    }
    Ok(())
}

#[stable(feature = "core_thw", since = "1.0.0")]
//# 1555 in fmt/mod.rs
impl<'a> Formatter<'a> {
    //# 1702 in fmt/mod.rs
    #[stable(feature = "core_thw", since = "1.0.0")]
    pub fn pad(&mut self, s: &str) -> Result {
        self.buf.write_str(s)
    }

    //# 2197 in fmt/mod.rs
    /// Creates a [`DebugStruct`] builder designed to assist with creation of
    /// [`fmt::Debug`] implementations for structs.
    ///
    /// [`fmt::Debug`]: self::Debug
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::fmt;
    /// use std::net::Ipv4Addr;
    ///
    /// struct Foo {
    ///     bar: i32,
    ///     baz: String,
    ///     addr: Ipv4Addr,
    /// }
    ///
    /// impl fmt::Debug for Foo {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_struct("Foo")
    ///             .field("bar", &self.bar)
    ///             .field("baz", &self.baz)
    ///             .field("addr", &format_args!("{}", self.addr))
    ///             .finish()
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     "Foo { bar: 10, baz: \"Hello World\", addr: 127.0.0.1 }",
    ///     format!("{:?}", Foo {
    ///         bar: 10,
    ///         baz: "Hello World".to_string(),
    ///         addr: Ipv4Addr::new(127, 0, 0, 1),
    ///     })
    /// );
    /// ```
    #[stable(feature = "core_thw", since = "1.0.0")]
    //# 2234 in fmt/mod.rs
    pub fn debug_struct<'b>(&'b mut self, name: &str) -> DebugStruct<'b, 'a> {
        //# In factory core, Formatter::debug_struct does NOT call self.write_str(name)
        //# immediately; instead, it passes name into DebugStruct::new(self, name) and
        //# defers printing name until the first .field(...) call or .finish()!
        //#
        //# In our simplified DebugStruct we omitted {:#?} indentation, printing name
        //# upfront in debug_struct produced the exact same output
        let _ = self.write_str(name);
        DebugStruct { fmt: self, has_fields: false }
    }

    //# 2366 in fmt/mod.rs
    // Creates a `DebugTuple` builder designed to assist with creation of
    /// `fmt::Debug` implementations for tuple structs.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::fmt;
    /// use std::marker::PhantomData;
    ///
    /// struct Foo<T>(i32, String, PhantomData<T>);
    ///
    /// impl<T> fmt::Debug for Foo<T> {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_tuple("Foo")
    ///             .field(&self.0)
    ///             .field(&self.1)
    ///             .field(&format_args!("_"))
    ///             .finish()
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     "Foo(10, \"Hello\", _)",
    ///     format!("{:?}", Foo(10, "Hello".to_string(), PhantomData::<u8>))
    /// );
    /// ```
    #[stable(feature = "core_thw", since = "1.0.0")]
    //# 2393 in fmt/mod.rs
    pub fn debug_tuple<'b>(&'b mut self, name: &str) -> DebugTuple<'b, 'a> {
        //# see comment above
        let _ = self.write_str(name);
        DebugTuple { fmt: self, fields: 0, empty_name: name.is_empty() }
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
//# 2702 in fmt/mod.rs
impl Debug for str {
    //# 2703 in fmt/mod.rs
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        //f.write_char('"')?;

        //# #[lang = "branch"] is not implemented yet
        //# but since UART writes are infallible and always return Ok(())
        //# we use 'let _ ='
        f.write_char('"')?;

        f.write_str(self)?;
        f.write_char('"')
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
//# 2751 in fmt/mod.rs
impl Display for str {
    //# 2753
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(self)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
//# 2759 in fmt/mod.rs
impl Debug for char {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_char('\'')?;
        f.write_char(*self)?;
        f.write_char('\'')
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
//# 2772 in fmt/mod.rs
impl Display for char {
    #[inline]
    //# 2774
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_char(*self)
    }
}

//# 2782 in fmt/mod.rs
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Pointer for *const T {
    //# 2784 in fmt/mod.rs
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(&Hex((*self as *const ()) as usize as u32), f)
    }
}

// Slices (`[T]`) & Arrays (`[T; N]`) -> `[a, b, c]`)
//# In standard Rust (core::fmt), slices [T], arrays [T; N], tuples (A, B), and Option<T>
//# deliberately implement ONLY Debug (and NOT Display) because there is no single universal
//# "human-readable" way to format a collection—for instance, should [72, 105] print as 
//# "[72, 105]", "Hi" (ASCII/UTF-8), "72 105", or "72\n105"?
#[stable(feature = "core_thw", since = "1.0.0")]
//# 2907 in fmt/mod.rs
impl<T: Debug> Debug for [T] {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_char('[')?;
        let mut first = true;
        for item in self {
            if !first {
                f.write_str(", ")?;
            }
            first = false;
            item.fmt(f)?;
        }
        f.write_char(']')
    }
}

//# Implementing all integers here instead of fmt/num.rs

#[inline]
fn fmt_u32(mut n: u32, f: &mut Formatter<'_>) -> Result {
    let mut buf = [0u8; 10]; // u32::MAX = 4_294_967_295 (10 digits)
    let mut idx = buf.len();
    if n == 0 {
        return f.write_str("0");
    }
    while n > 0 {
        idx -= 1;
        buf[idx] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    // SAFETY: `buf[idx..]` only contains ASCII digits `b'0'..=b'9'`.
    f.write_str(unsafe { crate::str::from_utf8_unchecked(&buf[idx..]) })
}

#[inline]
fn fmt_u128(mut n: u128, f: &mut Formatter<'_>) -> Result {
    let mut buf = [0u8; 39]; // u128::MAX has 39 decimal digits
    let mut idx = buf.len();
    if n == 0 {
        return f.write_str("0");
    }
    while n > 0 {
        idx -= 1;
        buf[idx] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    // SAFETY: `buf[idx..]` only contains ASCII digits `b'0'..=b'9'`.
    f.write_str(unsafe { crate::str::from_utf8_unchecked(&buf[idx..]) })
}

macro_rules! impl_uint_fmt {
    ($helper:ident => $($t:ty),+ $(,)?) => {
        $(
            #[stable(feature = "core_thw", since = "1.0.0")]
            impl Display for $t {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                    //# automatically infer the target type from the parameter type expected by
                    //# $helper (u32 when $helper is fmt_u32, or u128 when $helper is fmt_u128)!"
                    $helper(*self as _, f)
                }
            }

            #[stable(feature = "core_thw", since = "1.0.0")]
            impl Debug for $t {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                    Display::fmt(self, f)
                }
            }
        )+
    };
}

macro_rules! impl_int_fmt {
    ($helper:ident => $($t:ty),+ $(,)?) => {
        $(
            #[stable(feature = "core_thw", since = "1.0.0")]
            impl Display for $t {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                    if *self < 0 {
                        f.write_char('-')?;
                    }
                    $helper(self.unsigned_abs() as _, f)
                }
            }

            #[stable(feature = "core_thw", since = "1.0.0")]
            impl Debug for $t {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                    Display::fmt(self, f)
                }
            }
        )+
    };
}

// Generate Display + Debug for all unsigned and signed integer types:
impl_uint_fmt!(fmt_u32 => u8, u16, u32, usize);
impl_uint_fmt!(fmt_u128 => u64, u128);

impl_int_fmt!(fmt_u32 => i8, i16, i32, isize);
impl_int_fmt!(fmt_u128 => i64, i128);

// Hex Wrapper (`Hex(0x1000_0000)` -> `0x10000000`)
#[stable(feature = "core_thw", since = "1.0.0")]
#[derive(Copy, Clone)]
pub struct Hex(pub u32);

#[inline]
fn fmt_hex_digits(val: u32, f: &mut super::Formatter<'_>) -> super::Result {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 8];
    for i in 0..8 {
        buf[7 - i] = HEX[((val >> (i * 4)) & 0xf) as usize];
    }
    f.write_str(unsafe { crate::str::from_utf8_unchecked(&buf) })
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Display for Hex {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str("0x")?;
        fmt_hex_digits(self.0, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Debug for Hex {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(self, f)
    }
}

// We implement f32 and f64 here instead of fmt/float.rs

// `f32` and `f64` with 4 and 6 decimal precision + NaN/Inf handling
fn write_float(mut val: f64, decimals: u32, f: &mut Formatter<'_>) -> Result {
    if val.is_nan() {
        return f.write_str("NaN");
    }
    if val.is_sign_negative() {
        f.write_char('-')?;
        val = -val;
    }
    if val.is_infinite() {
        return f.write_str("inf");
    }

    let int_part = val as u32;
    Display::fmt(&int_part, f)?;
    f.write_char('.')?;

    let mut frac = val - (int_part as f64);
    let mut i = 0;
    while i < decimals {
        frac *= 10.0;
        let digit = frac as u8;
        f.write_char((b'0' + digit) as char)?;
        frac -= digit as f64;
        i += 1;
    }
    Ok(())
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Display for f32 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write_float(*self as f64, 4, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Debug for f32 {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(self, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Display for f64 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write_float(*self, 6, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl Debug for f64 {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(self, f)
    }
}

//# We implement DebugStruct and DebugTuple here instead of fmt/builders.rs

//# 53 in fmt/builders.rs
/// A struct to help with [`fmt::Debug`](Debug) implementations.
///
/// This is useful when you wish to output a formatted struct as a part of your
/// [`Debug::fmt`] implementation.
///
/// This can be constructed by the [`Formatter::debug_struct`] method.
///
/// # Examples
///
/// ```
/// use std::fmt;
///
/// struct Foo {
///     bar: i32,
///     baz: String,
/// }
///
/// impl fmt::Debug for Foo {
///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
///         fmt.debug_struct("Foo")
///            .field("bar", &self.bar)
///            .field("baz", &self.baz)
///            .finish()
///     }
/// }
///
/// assert_eq!(
///     format!("{:?}", Foo { bar: 10, baz: "Hello World".to_string() }),
///     r#"Foo { bar: 10, baz: "Hello World" }"#,
/// );
/// ```
#[must_use = "must eventually call `finish()` on Debug builders"]
#[allow(missing_debug_implementations)]
#[stable(feature = "core_thw", since = "1.0.0")]
#[rustc_diagnostic_item = "DebugStruct"]
//# 88 in fmt/builders.rs
pub struct DebugStruct<'a, 'b: 'a> {
    fmt: &'a mut Formatter<'b>,
    has_fields: bool,
}

//# 102 in fmt/builders.rs
impl<'a, 'b: 'a> DebugStruct<'a, 'b> {
    //# 103 in fmt/builders.rs
    /// Adds a new field to the generated struct output.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fmt;
    ///
    /// struct Bar {
    ///     bar: i32,
    ///     another: String,
    /// }
    ///
    /// impl fmt::Debug for Bar {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_struct("Bar")
    ///            .field("bar", &self.bar) // We add `bar` field.
    ///            .field("another", &self.another) // We add `another` field.
    ///            // We even add a field which doesn't exist (because why not?).
    ///            .field("nonexistent_field", &1)
    ///            .finish() // We're good to go!
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     format!("{:?}", Bar { bar: 10, another: "Hello World".to_string() }),
    ///     r#"Bar { bar: 10, another: "Hello World", nonexistent_field: 1 }"#,
    /// );
    /// ```
    #[stable(feature = "debug_builders", since = "1.2.0")]
    //# 132 in fmt/builders.rs
    pub fn field(&mut self, name: &str, value: &dyn Debug) -> &mut Self {
        let _ = self.fmt.write_str(if self.has_fields { ", " } else { " { " });
        let _ = self.fmt.write_str(name);
        let _ = self.fmt.write_str(": ");
        let _ = value.fmt(self.fmt);
        self.has_fields = true;
        self
    }

    //# 216 in fmt/builders.rs
    /// Finishes output and returns any error encountered.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fmt;
    ///
    /// struct Bar {
    ///     bar: i32,
    ///     baz: String,
    /// }
    ///
    /// impl fmt::Debug for Bar {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_struct("Bar")
    ///            .field("bar", &self.bar)
    ///            .field("baz", &self.baz)
    ///            .finish() // You need to call it to "finish" the
    ///                      // struct formatting.
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     format!("{:?}", Bar { bar: 10, baz: "Hello World".to_string() }),
    ///     r#"Bar { bar: 10, baz: "Hello World" }"#,
    /// );
    /// ```
    #[stable(feature = "debug_builders", since = "1.2.0")]
    //# 244 in fmt/builders.rs
    pub fn finish(&mut self) -> Result {
        if self.has_fields {
            self.fmt.write_str(" }")
        } else {
            Ok(())
        }
    }
}

//# 258 in fmt/builders.rs
/// A struct to help with [`fmt::Debug`](Debug) implementations.
///
/// This is useful when you wish to output a formatted tuple as a part of your
/// [`Debug::fmt`] implementation.
///
/// This can be constructed by the [`Formatter::debug_tuple`] method.
///
/// # Examples
///
/// ```
/// use std::fmt;
///
/// struct Foo(i32, String);
///
/// impl fmt::Debug for Foo {
///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
///         fmt.debug_tuple("Foo")
///            .field(&self.0)
///            .field(&self.1)
///            .finish()
///     }
/// }
///
/// assert_eq!(
///     format!("{:?}", Foo(10, "Hello World".to_string())),
///     r#"Foo(10, "Hello World")"#,
/// );
/// ```
#[must_use = "must eventually call `finish()` on Debug builders"]
#[allow(missing_debug_implementations)]
#[stable(feature = "debug_builders", since = "1.2.0")]
//# 289 in fmt/builders.rs
pub struct DebugTuple<'a, 'b: 'a> {
    fmt: &'a mut Formatter<'b>,
    fields: usize,
    empty_name: bool,
}

//# 304 in fmt/builders.rs
impl<'a, 'b: 'a> DebugTuple<'a, 'b> {
    //# 305 in fmt/builders.rs
    /// Adds a new field to the generated tuple struct output.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fmt;
    ///
    /// struct Foo(i32, String);
    ///
    /// impl fmt::Debug for Foo {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_tuple("Foo")
    ///            .field(&self.0) // We add the first field.
    ///            .field(&self.1) // We add the second field.
    ///            .finish() // We're good to go!
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     format!("{:?}", Foo(10, "Hello World".to_string())),
    ///     r#"Foo(10, "Hello World")"#,
    /// );
    /// ```
    #[stable(feature = "debug_builders", since = "1.2.0")]
    //# 329 in fmt/builders.rs
    pub fn field(&mut self, value: &dyn Debug) -> &mut Self {
        if self.fields == 0 {
            if !self.empty_name {
                let _ = self.fmt.write_str("(");
            }
        } else {
            let _ = self.fmt.write_str(", ");
        }
        let _ = value.fmt(self.fmt);
        self.fields += 1;
        self
    }

    //# 406 in fmt/builders.rs
    /// Finishes output and returns any error encountered.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::fmt;
    ///
    /// struct Foo(i32, String);
    ///
    /// impl fmt::Debug for Foo {
    ///     fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         fmt.debug_tuple("Foo")
    ///            .field(&self.0)
    ///            .field(&self.1)
    ///            .finish() // You need to call it to "finish" the
    ///                      // tuple formatting.
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     format!("{:?}", Foo(10, "Hello World".to_string())),
    ///     r#"Foo(10, "Hello World")"#,
    /// );
    /// ```
    #[stable(feature = "debug_builders", since = "1.2.0")]
    //# 431 in fmt/builders.rs
    pub fn finish(&mut self) -> Result {
        if self.fields > 0 && !self.empty_name {
            self.fmt.write_str(")")
        } else {
            Ok(())
        }
    }
}

//# Standalone 'debug_struct_field1(-5)_finish' and 'debug_tuple_field1(-5)_finish' functions
//# shrink `derive(Debug)` code, for faster compilation and smaller binaries.
//# `debug_struct_fields_finish` and 'debug_tuple_field_finish' are more general, but the
//# numbered ones are faster for 1-5 fields.
macro_rules! debug_field_finish_helpers {
    ($($tuple_fn:ident, $struct_fn:ident => ($($n:ident : $v:ident),+));+ $(;)?) => {

        impl<'a> Formatter<'a> {
            $(
                #[doc(hidden)]
                #[stable(feature = "rust1", since = "1.0.0")]
                pub fn $tuple_fn(&mut self, name: &str, $($v: &dyn Debug),+) -> Result {
                    let mut b = self.debug_tuple(name);
                    $(b.field($v);)+
                    b.finish()
                }

                #[doc(hidden)]
                #[stable(feature = "rust1", since = "1.0.0")]
                pub fn $struct_fn(&mut self, name: &str, $($n: &str, $v: &dyn Debug),+) -> Result {
                    let mut b = self.debug_struct(name);
                    $(b.field($n, $v);)+
                    b.finish()
                }
            )+
        }
    };
}

debug_field_finish_helpers! {
    debug_tuple_field1_finish, debug_struct_field1_finish => (n1: v1);
    debug_tuple_field2_finish, debug_struct_field2_finish => (n1: v1, n2: v2);
    debug_tuple_field3_finish, debug_struct_field3_finish => (n1: v1, n2: v2, n3: v3);
    debug_tuple_field4_finish, debug_struct_field4_finish => (n1: v1, n2: v2, n3: v3, n4: v4);
    debug_tuple_field5_finish, debug_struct_field5_finish => (n1: v1, n2: v2, n3: v3, n4: v4, n5: v5);
}

// for implementing new_octal, new_lower_hex, new_upper_hex, new_binary
// formats witha common hex value
#[stable(feature = "core_thw", since = "1.0.0")]
pub trait HexFallback {
    #[stable(feature = "core_thw", since = "1.0.0")]
    fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result;
}

macro_rules! impl_hex_fallback {
    ($($t:ty),+ $(,)?) => {
        $(
            #[stable(feature = "core_thw", since = "1.0.0")]
            impl HexFallback for $t {
                #[inline]
                fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result {
                    super::Display::fmt(&super::Hex(*self as u32), f)
                }
            }
        )+
    };
}

// 8-bit to 32-bit integers fit directly into `Hex(u32)`:
impl_hex_fallback!(u8, u16, u32, usize, i8, i16, i32, isize);

// 64-bit and 128-bit integers
#[stable(feature = "core_thw", since = "1.0.0")]
impl HexFallback for u64 {
    #[inline]
    fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result {
        super::Display::fmt(&super::Hex((*self >> 32) as u32), f)?;
        fmt_hex_digits(*self as u32, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl HexFallback for i64 {
    #[inline]
    fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result {
        (*self as u64).fmt_hex(f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl HexFallback for u128 {
    #[inline]
    fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result {
        ((*self >> 64) as u64).fmt_hex(f)?;
        fmt_hex_digits((*self >> 32) as u32, f)?;
        fmt_hex_digits(*self as u32, f)
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl HexFallback for i128 {
    #[inline]
    fn fmt_hex(&self, f: &mut super::Formatter<'_>) -> super::Result {
        (*self as u128).fmt_hex(f)
    }
}

macro_rules! alias_hex_argument_new {
    ($($fn_name:ident),+ $(,)?) => {
        $(
            #[inline]
            pub const fn $fn_name<T: HexFallback>(x: &T) -> Argument<'_> {
                argument_new!(T, x, HexFallback::fmt_hex)
            }
        )+
    };
}

#[unstable(feature = "fmt_internals", issue = "none")]
#[rustc_const_unstable(feature = "fmt_internals", issue = "none")]
impl Argument<'_> {
    //# 122 - 130 and 138 in fmt/rt.rs
    alias_hex_argument_new!(
        new_lower_hex,
        new_upper_hex,
        new_binary,
        new_octal,
    );

    #[inline]
    //# 142 in fmt/rt.rs
    pub const fn new_lower_exp<T: super::Display>(x: &T) -> Argument<'_> {
        argument_new!(T, x, super::Display::fmt)
    }

    #[inline]
    //# 146 in fmt/rt.rs
    pub const fn new_upper_exp<T: super::Display>(x: &T) -> Argument<'_> {
        argument_new!(T, x, super::Display::fmt)
    }
}
