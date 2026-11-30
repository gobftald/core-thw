pub trait UWrite {
    fn write_str(&mut self, s: &str);

    fn write_byte(&mut self, b: u8) {
        let buf = [b];
        // SAFETY: callers only pass valid single-byte ASCII to `write_byte`
        //# it is a simple transmute
        let s = unsafe { core::str::from_utf8_unchecked(&buf) };
        self.write_str(s);
    }
}

pub trait UDisplay {
    fn fmt<W: UWrite>(&self, w: &mut W);
}

// Strings
impl UDisplay for &str {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_str(self);
    }
}

// References
impl<T: UDisplay> UDisplay for &T {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        (*self).fmt(w);
    }
}

// Boolean
impl UDisplay for bool {
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_str(if *self { "true" } else { "false" });
    }
}

// Only for ASCII 'char'
impl UDisplay for char {
    #[inline]
    fn fmt<W: UWrite>(&self, w: &mut W) {
        w.write_byte(*self as u8);
    }
}

// Slices (`&[T]` -> `[a, b, c]`)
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