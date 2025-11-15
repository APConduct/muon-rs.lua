#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Value(u64);

impl Value {
    pub const QUAN: u64 = 0x7FFC_0000_0000_0000;
    pub const SIGN_BIT: u64 = 0x8000_0000_0000_0000;
    pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
    pub const PAYLOAD_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

    pub const TAG_NIL: u64 = 0xFFFE_0000_0000_0000;
    pub const TAG_FALSE: u64 = 0xFFFD_0000_0000_0000;
    pub const TAG_TRUE: u64 = 0xFFFC_0000_0000_0000;
    pub const TAG_STRING: u64 = 0xFFFA_0000_0000_0000;
    pub const TAG_TABLE: u64 = 0xFFF9_0000_0000_0000;

    pub fn nil() -> Self {
        Self(Self::TAG_NIL)
    }

    pub fn boolean(b: bool) -> Self {
        if b {
            Self(Self::TAG_TRUE)
        } else {
            Self(Self::TAG_FALSE)
        }
    }

    pub fn number(n: f64) -> Self {
        Self(n.to_bits())
    }

    // pub fn string(ptr: *mut GcString) -> Self {
    //     todo!()
    // }
}
