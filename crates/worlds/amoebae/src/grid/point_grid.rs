use crate::model::WorldPoint;
use crate::tuning::MAP_SIDE;

const COLUMNS: usize = 64;
const BUCKETS: usize = COLUMNS * COLUMNS;
const BUCKET_SIZE: f32 = MAP_SIDE / COLUMNS as f32;

/// Uniform buckets over the map holding item indices by their centre, rebuilt in place (a
/// counting sort) whenever the items move. Buckets are stored row by row, so the buckets of one
/// row of a query square are one contiguous run of `entries`.
#[derive(Debug)]
pub(crate) struct PointGrid {
    /// `starts[b]..starts[b + 1]` is bucket `b` in `entries`.
    starts: Vec<u32>,
    cursor: Vec<u32>,
    entries: Vec<u32>,
}

impl PointGrid {
    pub(crate) fn with_capacity(items: usize) -> Self {
        Self {
            starts: vec![0; BUCKETS + 1],
            cursor: vec![0; BUCKETS],
            entries: Vec::with_capacity(items),
        }
    }

    fn column(coordinate: f32) -> usize {
        // `as` saturates and maps NaN to 0.
        ((coordinate / BUCKET_SIZE) as usize).min(COLUMNS - 1)
    }

    fn bucket(point: WorldPoint) -> usize {
        Self::column(point.y) * COLUMNS + Self::column(point.x)
    }

    /// `position` returns `None` for items to leave out (removed ones). Stays within the
    /// capacity given at construction as long as the items do.
    pub(crate) fn rebuild<T>(&mut self, items: &[T], position: impl Fn(&T) -> Option<WorldPoint>) {
        self.starts.fill(0);
        for item in items {
            if let Some(point) = position(item)
                && let Some(count) = self.starts.get_mut(Self::bucket(point) + 1)
            {
                *count += 1;
            }
        }
        let mut running = 0;
        for start in &mut self.starts {
            running += *start;
            *start = running;
        }
        self.entries.clear();
        self.entries.resize(running as usize, 0);
        if let Some(starts) = self.starts.get(..BUCKETS) {
            self.cursor.copy_from_slice(starts);
        }
        for (index, item) in items.iter().enumerate() {
            let Some(point) = position(item) else {
                continue;
            };
            let Some(cursor) = self.cursor.get_mut(Self::bucket(point)) else {
                continue;
            };
            if let Some(entry) = self.entries.get_mut(*cursor as usize) {
                *entry = index as u32;
            }
            *cursor += 1;
        }
    }

    /// Calls `visit` with every item whose centre lies in a bucket touching the square of half
    /// side `reach` around `center`; the caller checks the exact distance.
    pub(crate) fn for_each_near(
        &self,
        center: WorldPoint,
        reach: f32,
        mut visit: impl FnMut(usize),
    ) {
        let first_column = Self::column(center.x - reach);
        let last_column = Self::column(center.x + reach);
        let first_row = Self::column(center.y - reach);
        let last_row = Self::column(center.y + reach);
        for row in first_row..=last_row {
            let from = self.starts.get(row * COLUMNS + first_column);
            let to = self.starts.get(row * COLUMNS + last_column + 1);
            let (Some(&from), Some(&to)) = (from, to) else {
                continue;
            };
            let Some(run) = self.entries.get(from as usize..to as usize) else {
                continue;
            };
            for &index in run {
                visit(index as usize);
            }
        }
    }
}
