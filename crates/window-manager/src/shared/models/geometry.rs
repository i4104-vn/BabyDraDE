
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Point<T> {
    pub(crate) x: T,
    pub(crate) y: T,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Size<T> {
    pub(crate) w: T,
    pub(crate) h: T,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rectangle<T> {
    pub(crate) loc: Point<T>,
    pub(crate) size: Size<T>,
}

impl<T> From<(T, T)> for Point<T> {
    fn from((x, y): (T, T)) -> Self {
        Self { x, y }
    }
}

impl<T> From<(T, T)> for Size<T> {
    fn from((w, h): (T, T)) -> Self {
        Self { w, h }
    }
}

impl<T> Rectangle<T> {
    pub(crate) fn new(loc: Point<T>, size: Size<T>) -> Self {
        Self { loc, size }
    }
}

impl<T> std::ops::Add for Point<T>
where
    T: std::ops::Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_add_component_wise() {
        assert_eq!(
            Point::from((1, 2)) + Point::from((3, 4)),
            Point::from((4, 6))
        );
    }
}
