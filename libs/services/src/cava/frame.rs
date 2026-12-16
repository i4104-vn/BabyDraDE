#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpectrumFrame {
    bars: Vec<f32>,
}

impl SpectrumFrame {
    pub fn new(bars: Vec<f32>) -> Self {
        Self {
            bars: bars
                .into_iter()
                .map(|level| {
                    if level.is_finite() {
                        level.clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn bars(&self) -> &[f32] {
        &self.bars
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.bars.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bars.is_empty()
    }

    #[must_use]
    pub fn level(&self, index: usize) -> f32 {
        self.bars.get(index).copied().unwrap_or(0.0)
    }

    #[must_use]
    pub fn downsampled(&self, target: usize) -> Vec<f32> {
        if target == 0 || self.bars.is_empty() {
            return Vec::new();
        }
        if target >= self.bars.len() {
            return self.bars.clone();
        }
        let mut levels = Vec::with_capacity(target);
        for index in 0..target {
            let start = index * self.bars.len() / target;
            let end = ((index + 1) * self.bars.len() / target).max(start + 1);
            let bucket = &self.bars[start..end.min(self.bars.len())];
            let average = bucket.iter().sum::<f32>() / bucket.len() as f32;
            levels.push(average.clamp(0.0, 1.0));
        }
        levels
    }

    pub(crate) fn parse_ascii(text: &str, bar_delimiter: u8, ascii_max_range: u32) -> Option<Self> {
        if ascii_max_range == 0 || !bar_delimiter.is_ascii() {
            return None;
        }
        let delimiter = char::from(bar_delimiter);
        let bars = text
            .split(|c: char| c == delimiter || c.is_whitespace())
            .filter(|token| !token.is_empty())
            .filter_map(|token| token.parse::<f32>().ok())
            .filter(|value| value.is_finite())
            .map(|value| (value / ascii_max_range as f32).clamp(0.0, 1.0))
            .collect::<Vec<f32>>();
        if bars.is_empty() {
            None
        } else {
            Some(Self { bars })
        }
    }
}

impl From<Vec<f32>> for SpectrumFrame {
    fn from(bars: Vec<f32>) -> Self {
        Self::new(bars)
    }
}

impl FromIterator<f32> for SpectrumFrame {
    fn from_iter<T: IntoIterator<Item = f32>>(iter: T) -> Self {
        Self::new(iter.into_iter().collect())
    }
}
