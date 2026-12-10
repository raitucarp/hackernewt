//! How wide threads and the article reader may grow (a reading preference).

use serde::{Deserialize, Serialize};

/// How wide threads and the article reader may grow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadingWidth {
    /// The whole column.
    #[default]
    Full,
    Wide,
    /// A comfortable line length for long reads.
    Comfortable,
}

impl ReadingWidth {
    pub const ALL: [ReadingWidth; 3] = [ReadingWidth::Full, ReadingWidth::Wide, ReadingWidth::Comfortable];

    /// The widest the content gets, in pixels; `None` fills the column.
    pub fn max(self) -> Option<f32> {
        match self {
            ReadingWidth::Full => None,
            ReadingWidth::Wide => Some(1040.),
            ReadingWidth::Comfortable => Some(760.),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ReadingWidth::Full => "Full width",
            ReadingWidth::Wide => "Wide",
            ReadingWidth::Comfortable => "Comfortable",
        }
    }
}
