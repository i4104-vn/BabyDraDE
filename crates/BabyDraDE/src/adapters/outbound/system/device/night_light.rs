use common::enums::NightLightState;
use services::system::display;

pub fn active() -> bool {
    display::is_night_light_active()
}

pub fn set(state: NightLightState) {
    display::set_night_light(state);
}
