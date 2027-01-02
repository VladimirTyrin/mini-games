/// Cells in rows, as a [`super::Convolution`] goes over them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
}

impl Grid {
    /// Where every `stride`-th cell of every `stride`-th row is kept.
    pub fn thinned(self, stride: usize) -> Self {
        Self {
            width: self.width.div_ceil(stride.max(1)),
            height: self.height.div_ceil(stride.max(1)),
        }
    }

    pub fn cell_count(self) -> usize {
        self.width * self.height
    }
}
