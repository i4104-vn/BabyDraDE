
mod connection;
mod discovery;
mod ids;
mod menu;

#[cfg(test)]
mod tests;

pub(super) use discovery::find_atspi_menubar;
pub(super) use ids::{atspi_bus_name, encode_atspi_source};
pub(super) use menu::{activate_atspi_action, fetch_atspi_menu};
