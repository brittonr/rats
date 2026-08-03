//! Nominal row/column positions and coordinate diagnostics.

/// A primitive coordinate cannot be represented at the requested boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateError {
    HostOverflow { value: u64 },
    StableWidthOverflow,
    RendererOverflow,
}

impl std::fmt::Display for CoordinateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HostOverflow { value } => {
                write!(formatter, "spreadsheet.coordinate.host-overflow:{value}")
            }
            Self::StableWidthOverflow => {
                write!(formatter, "spreadsheet.coordinate.stable-width-overflow")
            }
            Self::RendererOverflow => write!(formatter, "spreadsheet.coordinate.renderer-overflow"),
        }
    }
}

impl std::error::Error for CoordinateError {}

macro_rules! coordinate_type {
    ($name:ident) => {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(usize);

        impl $name {
            pub const ZERO: Self = Self(0);
            pub(crate) const fn from_host(value: usize) -> Self {
                Self(value)
            }
            pub(crate) const fn host(self) -> usize {
                self.0
            }
            pub fn to_u64(self) -> Result<u64, CoordinateError> {
                u64::try_from(self.0).map_err(|_| CoordinateError::StableWidthOverflow)
            }
            pub fn to_renderer_u16(self) -> Result<u16, CoordinateError> {
                u16::try_from(self.0).map_err(|_| CoordinateError::RendererOverflow)
            }
        }

        impl TryFrom<u64> for $name {
            type Error = CoordinateError;
            fn try_from(value: u64) -> Result<Self, Self::Error> {
                usize::try_from(value)
                    .map(Self)
                    .map_err(|_| CoordinateError::HostOverflow { value })
            }
        }
    };
}

coordinate_type!(RowIndex);
coordinate_type!(ColumnIndex);
coordinate_type!(RowCount);
coordinate_type!(ColumnCount);

/// A malformed or unrepresentable A1 address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A1ParseError {
    Empty,
    MissingColumn,
    MissingRow,
    InvalidCharacter,
    ZeroRow,
    Overflow,
}

impl std::fmt::Display for A1ParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Self::Empty => "empty",
            Self::MissingColumn => "missing-column",
            Self::MissingRow => "missing-row",
            Self::InvalidCharacter => "invalid-character",
            Self::ZeroRow => "zero-row",
            Self::Overflow => "overflow",
        };
        write!(formatter, "spreadsheet.address.{code}")
    }
}

impl std::error::Error for A1ParseError {}
