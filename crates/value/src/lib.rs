use std::fmt;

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
    pub const TAG_STRING: u64 = 0xFFFB_0000_0000_0000;
    pub const TAG_TABLE: u64 = 0xFFFA_0000_0000_0000;
    pub const TAG_FUNCTION: u64 = 0xFFF9_0000_0000_0000;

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

    pub fn is_nil(&self) -> bool {
        self.0 == Self::TAG_NIL
    }

    pub fn is_boolean(&self) -> bool {
        self.0 == Self::TAG_TRUE || self.0 == Self::TAG_FALSE
    }

    pub fn is_number(&self) -> bool {
        (self.0 & Self::QUAN) != Self::QUAN || (self.0 & Self::SIGN_BIT) != 0
    }

    pub fn is_string(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_STRING
    }

    pub fn is_table(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_TABLE
    }

    pub fn is_function(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_FUNCTION
    }

    pub fn as_boolean(&self) -> Option<bool> {
        if self.0 == Self::TAG_TRUE {
            Some(true)
        } else if self.0 == Self::TAG_FALSE {
            Some(false)
        } else {
            None
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        if self.is_number() {
            Some(f64::from_bits(self.0))
        } else {
            None
        }
    }

    // pub fn as_string(&self) -> Option<&str> {
    //     if self.is_string() {
    //         unsafe {
    //             let ptr = self.0 as *mut GcString;
    //             Some(&(*ptr).value)
    //         }
    //     } else {
    //         None
    //     }
    // }

    // pub fn as_table(&self) -> Option<&Table> {
    //     if self.is_table() {
    //         unsafe {
    //             let ptr = self.0 as *mut Table;
    //             Some(&(*ptr))
    //         }
    //     } else {
    //         None
    //     }
    // }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_nil() {
            write!(f, "nil")
        } else if self.is_boolean() {
            write!(f, "{}", self.as_boolean().unwrap())
        } else if self.is_number() {
            write!(f, "{}", self.as_number().unwrap())
        } else if self.is_string() {
            write!(f, "string")
        } else if self.is_table() {
            write!(f, "table")
        } else if self.is_function() {
            write!(f, "function")
        } else {
            write!(f, "unknown")
        }
    }
}
