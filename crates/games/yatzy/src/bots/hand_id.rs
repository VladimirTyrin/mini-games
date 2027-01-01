/// A hand of up to five dice, their order aside: its place in [`super::HandTable`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HandId(pub(super) u16);

impl HandId {
    pub(crate) fn index(self) -> usize {
        usize::from(self.0)
    }
}
