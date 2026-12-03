
#[stable(feature = "core_thw", since = "1.0.0")]
pub trait UWrite {
    #[stable(feature = "core_thw", since = "1.0.0")]
    fn write_str(&mut self, s: &str);

    #[stable(feature = "core_thw", since = "1.0.0")]
    fn write_byte(&mut self, b: u8) {
        let buf = [b];
        // SAFETY: callers only pass valid single-byte ASCII to `write_byte`
        //# it is a simple transmute
        let s = unsafe { core::str::from_utf8_unchecked(&buf) };
        self.write_str(s);
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
pub trait UDisplay {
    #[stable(feature = "core_thw", since = "1.0.0")]
    fn fmt<W: UWrite>(&self, w: &mut W);
}

// Strings
#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for &str {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_str(self);
    }
}

// References
#[stable(feature = "core_thw", since = "1.0.0")]
impl<T: UDisplay> UDisplay for &T {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        (*self).fmt(w);
    }
}

// Boolean
#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for bool {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_str(if *self { "true" } else { "false" });
    }
}

// Only for ASCII 'char'
#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for char {
    #[inline]
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_byte(*self as u8);
    }
}

// Slices (`&[T]` -> `[a, b, c]`)
#[stable(feature = "core_thw", since = "1.0.0")]
impl<T: UDisplay> UDisplay for &[T] {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_byte(b'[');
        let mut first = true;
        for item in *self {
            if !first {
                w.write_str(", ");
            }
            first = false;
            item.fmt(w);
        }
        w.write_byte(b']');
    }
}

// Integers & Hex
#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for u32 {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        //# u32 can NEVER be bigger than 10 digits - (u32::MAX = 2^32 - 1) is 4,294,967,295
        let mut buf = [0u8; 10];
        let mut n = *self;
        let mut i = buf.len();
        loop {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let s = unsafe { core::mem::transmute::<&[u8], &str>(&buf[i..]) };
        w.write_str(s);
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for usize {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        (*self as u32).fmt(w);
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for i32 {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        if *self < 0 {
            w.write_byte(b'-');
        }
        self.unsigned_abs().fmt(w);
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
pub struct Hex(pub u32);

#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for Hex {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        w.write_str("0x");
        for shift in (0..8).rev() {
            let nibble = ((self.0 >> (shift * 4)) & 0xF) as usize;
            w.write_byte(HEX[nibble]);
        }
    }
}

// 6. Floating-point (`f32` and `f64` with fixed 4-decimal precision + NaN/Inf handling)
fn fmt_float<W: UWrite>(mut val: f64, w: &mut W) {
    if val.is_nan() {
        w.write_str("NaN");
        return;
    }
    if val.is_sign_negative() {
        w.write_byte(b'-');
        val = -val;
    }
    if val.is_infinite() {
        w.write_str("inf");
        return;
    }
    // Scale by 10_000 (4 decimal places) with half-up rounding
    let scaled = (val * 10_000.0 + 0.5) as u64;
    let whole = (scaled / 10_000) as u32;
    let frac = (scaled % 10_000) as u32;

    whole.fmt(w);
    w.write_byte(b'.');

    // Zero-pad 4 fractional digits (e.g. `5` -> `0005`)
    let mut div = 1000u32;
    while div > 0 {
        w.write_byte(b'0' + ((frac / div) % 10) as u8);
        div /= 10;
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for f32 {
    #[inline]
    fn fmt<W: UWrite>(&self, w: &mut W) {
        fmt_float(*self as f64, w);
    }
}

#[stable(feature = "core_thw", since = "1.0.0")]
impl UDisplay for f64 {
    #[inline]
    fn fmt<W: UWrite>(&self, w: &mut W) {
        fmt_float(*self, w);
    }
}
