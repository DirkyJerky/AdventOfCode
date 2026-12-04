/// A frequency bucket, with ordering and equality based on the `count` and not the `value`
#[derive(Clone, Copy, Hash)]
pub struct Frequencies {
    pub value: u32,
    pub count: usize,
}

impl PartialEq for Frequencies {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for Frequencies {}

impl PartialOrd for Frequencies {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Frequencies {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}
