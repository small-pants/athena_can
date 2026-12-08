//! Signal descriptions and little-endian (Intel) bit packing.
//!
//! Every field on the bus is described once, as a `Signal`. The message
//! encoders and decoders read and write through these descriptions, and the
//! Markdown and DBC generators print them, so a bit position can't differ
//! between the code and the documentation.

/// Where a signal sits relative to a multiplexer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mux {
    /// Present in every frame of the message.
    Plain,
    /// This signal is the multiplexer.
    Multiplexor,
    /// Present only when the multiplexer has this value.
    Muxed(u8),
}

/// One field of a frame.
#[derive(Clone, Copy, Debug)]
pub struct Signal {
    /// DBC-safe name (letters, digits, underscores).
    pub name: &'static str,
    /// Start bit: bit 0 is the least significant bit of byte 0.
    pub start: u16,
    /// Length in bits.
    pub len: u8,
    pub signed: bool,
    /// Physical value = raw × factor + offset.
    pub factor: f64,
    pub offset: f64,
    pub unit: &'static str,
    /// The all-ones raw value (0x7FFF for a signed 16-bit field) means
    /// invalid: sensor fault or not available.
    pub invalid: bool,
    pub mux: Mux,
    /// Named raw values, for enums and selectors.
    pub values: &'static [(u64, &'static str)],
    pub comment: &'static str,
}

impl Signal {
    /// An unsigned field with factor 1 and no special values.
    pub const fn uint(name: &'static str, start: u16, len: u8) -> Self {
        Self {
            name,
            start,
            len,
            signed: false,
            factor: 1.0,
            offset: 0.0,
            unit: "",
            invalid: false,
            mux: Mux::Plain,
            values: &[],
            comment: "",
        }
    }

    /// A signed field with factor 1.
    pub const fn int(name: &'static str, start: u16, len: u8) -> Self {
        Self {
            signed: true,
            ..Self::uint(name, start, len)
        }
    }

    /// A one-bit flag.
    pub const fn flag(name: &'static str, start: u16) -> Self {
        Self::uint(name, start, 1)
    }

    pub const fn scaled(self, factor: f64, offset: f64, unit: &'static str) -> Self {
        Self {
            factor,
            offset,
            unit,
            ..self
        }
    }

    pub const fn with_invalid(self) -> Self {
        Self {
            invalid: true,
            ..self
        }
    }

    pub const fn muxed(self, mux: Mux) -> Self {
        Self { mux, ..self }
    }

    pub const fn with_values(self, values: &'static [(u64, &'static str)]) -> Self {
        Self { values, ..self }
    }

    pub const fn note(self, comment: &'static str) -> Self {
        Self { comment, ..self }
    }

    /// Largest raw value the field can hold.
    pub const fn raw_max(&self) -> u64 {
        if self.len >= 64 {
            u64::MAX
        } else {
            (1u64 << self.len) - 1
        }
    }

    /// The raw value meaning invalid: all ones, or for a signed field the
    /// largest positive value (0x7FFF for 16 bits).
    pub const fn invalid_raw(&self) -> u64 {
        if self.signed {
            (1u64 << (self.len - 1)) - 1
        } else {
            self.raw_max()
        }
    }

    // ---- Raw access ----

    pub fn get_raw(&self, data: &[u8]) -> u64 {
        let mut value = 0u64;
        for i in 0..self.len as u16 {
            let bit = self.start + i;
            let byte = data[(bit / 8) as usize];
            value |= (((byte >> (bit % 8)) & 1) as u64) << i;
        }
        value
    }

    pub fn put_raw(&self, data: &mut [u8], raw: u64) {
        for i in 0..self.len as u16 {
            let bit = self.start + i;
            let byte = &mut data[(bit / 8) as usize];
            let mask = 1u8 << (bit % 8);
            if (raw >> i) & 1 == 1 {
                *byte |= mask
            } else {
                *byte &= !mask
            }
        }
    }

    // ---- Typed access ----

    pub fn get_flag(&self, data: &[u8]) -> bool {
        self.get_raw(data) != 0
    }

    pub fn put_flag(&self, data: &mut [u8], on: bool) {
        self.put_raw(data, on as u64);
    }

    pub fn get_u(&self, data: &[u8]) -> u64 {
        self.get_raw(data)
    }

    /// None when the raw value is the invalid marker.
    pub fn get_opt_u(&self, data: &[u8]) -> Option<u64> {
        let raw = self.get_raw(data);
        (!(self.invalid && raw == self.invalid_raw())).then_some(raw)
    }

    /// Saturates to the field's range, never producing the invalid marker.
    pub fn put_u(&self, data: &mut [u8], value: u64) {
        let max = if self.invalid {
            self.invalid_raw() - 1
        } else {
            self.raw_max()
        };
        self.put_raw(data, value.min(max));
    }

    pub fn put_opt_u(&self, data: &mut [u8], value: Option<u64>) {
        match value {
            Some(v) => self.put_u(data, v),
            None => self.put_raw(data, self.invalid_raw()),
        }
    }

    pub fn get_i(&self, data: &[u8]) -> i64 {
        let raw = self.get_raw(data);
        let shift = 64 - self.len as u32;
        ((raw << shift) as i64) >> shift
    }

    pub fn get_opt_i(&self, data: &[u8]) -> Option<i64> {
        let raw = self.get_raw(data);
        (!(self.invalid && raw == self.invalid_raw())).then(|| self.get_i(data))
    }

    /// Saturates to the field's range, never producing the invalid marker.
    pub fn put_i(&self, data: &mut [u8], value: i64) {
        let min = -(1i64 << (self.len - 1));
        let mut max = (1i64 << (self.len - 1)) - 1;
        if self.invalid {
            max -= 1;
        }
        let v = value.clamp(min, max);
        self.put_raw(data, (v as u64) & self.raw_max());
    }

    pub fn put_opt_i(&self, data: &mut [u8], value: Option<i64>) {
        match value {
            Some(v) => self.put_i(data, v),
            None => self.put_raw(data, self.invalid_raw()),
        }
    }

    /// For an unsigned field with an offset in raw units (such as the
    /// −50 °C temperatures): `physical = raw + offset_raw`. Saturates.
    pub fn get_opt_offset(&self, data: &[u8], offset_raw: i64) -> Option<i64> {
        self.get_opt_u(data).map(|raw| raw as i64 + offset_raw)
    }

    pub fn put_opt_offset(&self, data: &mut [u8], value: Option<i64>, offset_raw: i64) {
        self.put_opt_u(data, value.map(|v| (v - offset_raw).max(0) as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_across_byte_boundaries_little_endian() {
        // 12 bits at bit 28: low 4 bits in byte 3's top nibble, high 8 in byte 4.
        let s = Signal::uint("X", 28, 12);
        let mut d = [0u8; 8];
        s.put_raw(&mut d, 0xABC);
        assert_eq!(d[3], 0xC0);
        assert_eq!(d[4], 0xAB);
        assert_eq!(s.get_raw(&d), 0xABC);
    }

    #[test]
    fn put_leaves_neighbouring_bits_alone() {
        let s = Signal::uint("X", 4, 4);
        let mut d = [0xFFu8; 1];
        s.put_raw(&mut d, 0);
        assert_eq!(d[0], 0x0F);
    }

    #[test]
    fn signed_fields_sign_extend() {
        let s = Signal::int("X", 0, 16);
        let mut d = [0u8; 2];
        s.put_i(&mut d, -500);
        assert_eq!(d, (-500i16).to_le_bytes());
        assert_eq!(s.get_i(&d), -500);
    }

    #[test]
    fn invalid_markers() {
        let u = Signal::uint("X", 0, 12).with_invalid();
        let i = Signal::int("Y", 0, 16).with_invalid();
        assert_eq!(u.invalid_raw(), 0xFFF);
        assert_eq!(i.invalid_raw(), 0x7FFF);

        let mut d = [0u8; 2];
        u.put_opt_u(&mut d, None);
        assert_eq!(u.get_opt_u(&d), None);
        // A huge valid value saturates below the marker.
        u.put_opt_u(&mut d, Some(99_999));
        assert_eq!(u.get_opt_u(&d), Some(0xFFE));

        i.put_opt_i(&mut d, Some(40_000));
        assert_eq!(i.get_opt_i(&d), Some(0x7FFE));
        i.put_opt_i(&mut d, None);
        assert_eq!(d, [0xFF, 0x7F]);
    }
}
