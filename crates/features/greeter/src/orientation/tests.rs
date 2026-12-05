<<<<<<< HEAD
use super::{auto::rotate_wl, config::user_home};
=======
use super::auto::rotate_wl;
>>>>>>> refs/remotes/origin/main
use wayland_client::protocol::wl_output::Transform;

#[test]
fn rotate_wl_keeps_mirrored_family_while_turning() {
    assert_eq!(rotate_wl(Transform::Normal, 1), Transform::_90);
    assert_eq!(rotate_wl(Transform::Normal, 4), Transform::Normal);
    assert_eq!(rotate_wl(Transform::Flipped90, 1), Transform::Flipped180);
}
