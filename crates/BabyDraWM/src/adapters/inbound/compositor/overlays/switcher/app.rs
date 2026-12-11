use common::constants::input::SWITCHER_SLOT_WIDTH;

pub(crate) fn scrub_index(start_x: f64, current_x: f64, base_index: usize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let steps = ((current_x - start_x) / SWITCHER_SLOT_WIDTH).round() as i64;
    (base_index as i64 + steps).rem_euclid(count as i64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_and_wraps_around_the_list() {
        assert_eq!(scrub_index(0.0, 60.0, 0, 3), 1);
        assert_eq!(scrub_index(0.0, -60.0, 0, 3), 2);
        assert_eq!(scrub_index(0.0, 180.0, 0, 3), 0);
        assert_eq!(scrub_index(0.0, 60.0, 0, 0), 0);
    }
}
