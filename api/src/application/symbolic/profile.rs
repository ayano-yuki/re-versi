/// Full-history and suffix encodings intentionally use different propagation
/// constraints. Their clause order is kept stable for solver performance.
#[derive(Clone, Copy)]
pub(super) enum Profile {
    FullHistory,
    FrontierSuffix,
}

impl Profile {
    pub fn from_offset(offset: usize) -> Self {
        if offset == 0 {
            Self::FullHistory
        } else {
            Self::FrontierSuffix
        }
    }

    pub fn is_suffix(self) -> bool {
        matches!(self, Self::FrontierSuffix)
    }
}

pub(super) const REVERSE_WINDOW: usize = 16;
