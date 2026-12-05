use smithay::reexports::{
    wayland_protocols::wp::text_input::zv3::server::{
        zwp_text_input_manager_v3::{self, ZwpTextInputManagerV3},
        zwp_text_input_v3::{self, ContentHint, ContentPurpose, ZwpTextInputV3},
    },
    wayland_server::{
        backend::GlobalId, protocol::wl_surface::WlSurface, Client, DataInit, Dispatch,
        DisplayHandle, GlobalDispatch, New, Resource, WEnum,
    },
};

use crate::app::state::BabydraState;

fn preedit_cursor(text: &str) -> i32 {
    text.len() as i32
}

fn preedit_argument(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

fn is_sensitive_content(hint: WEnum<ContentHint>, purpose: WEnum<ContentPurpose>) -> bool {
    let sensitive_hint = match hint {
        WEnum::Value(hint) => hint.contains(ContentHint::SensitiveData),
        WEnum::Unknown(_) => false,
    };
    sensitive_hint
        || matches!(
            purpose,
            WEnum::Value(ContentPurpose::Password | ContentPurpose::Pin)
        )
}

#[derive(Debug)]
struct TextInputInstance {
    resource: ZwpTextInputV3,
    enabled: bool,
    pending_enabled: Option<bool>,
    sensitive: bool,
    pending_sensitive: Option<bool>,
    serial: u32,
}

#[derive(Debug)]
pub(crate) struct CompositorTextInputState {
    _global: GlobalId,
    focused: Option<WlSurface>,
    instances: Vec<TextInputInstance>,
}

impl CompositorTextInputState {
    pub(crate) fn new(display: &DisplayHandle) -> Self {
        Self {
            _global: display.create_global::<BabydraState, ZwpTextInputManagerV3, _>(1, ()),
            focused: None,
            instances: Vec::new(),
        }
    }

    pub(crate) fn focus_changed(&mut self, focused: Option<WlSurface>) {
        if let Some(previous) = self.focused.take() {
            for instance in &self.instances {
                if instance.resource.id().same_client_as(&previous.id()) {
                    instance.resource.leave(&previous);
                }
            }
        }

        self.focused = focused;
        if let Some(current) = self.focused.as_ref() {
            for instance in &self.instances {
                if instance.resource.id().same_client_as(&current.id()) {
                    instance.resource.enter(current);
                }
            }
        }
    }

    pub(crate) fn has_active(&self) -> bool {
        self.active_index().is_some()
    }

    pub(crate) fn has_sensitive(&self) -> bool {
        self.active_index()
            .is_some_and(|index| self.instances[index].sensitive)
    }

    pub(crate) fn apply(
        &mut self,
        preedit: Option<&str>,
        delete_before: u32,
        commit: Option<&str>,
    ) -> bool {
        let Some(index) = self.active_index() else {
            return false;
        };
        let instance = &self.instances[index];
        if delete_before > 0 {
            instance.resource.delete_surrounding_text(delete_before, 0);
        }
        if let Some(text) = preedit {
            let cursor = preedit_cursor(text);
            instance
                .resource
                .preedit_string(preedit_argument(text), cursor, cursor);
        }
        if let Some(text) = commit {
            instance.resource.commit_string(Some(text.to_owned()));
        }

        instance.resource.done(instance.serial);
        true
    }

    pub(crate) fn clear_preedit(&mut self) {
        let _ = self.apply(Some(""), 0, None);
    }

    fn active_index(&self) -> Option<usize> {
        let focused = self.focused.as_ref()?;
        self.instances.iter().position(|instance| {
            instance.enabled
                && instance.resource.is_alive()
                && instance.resource.id().same_client_as(&focused.id())
        })
    }

    fn add(&mut self, resource: ZwpTextInputV3) {
        if let Some(focused) = self.focused.as_ref() {
            if resource.id().same_client_as(&focused.id()) {
                resource.enter(focused);
            }
        }
        self.instances.push(TextInputInstance {
            resource,
            enabled: false,
            pending_enabled: None,
            sensitive: false,
            pending_sensitive: None,
            serial: 0,
        });
    }

    fn request(&mut self, resource: &ZwpTextInputV3, request: zwp_text_input_v3::Request) {
        let Some(focused) = self.focused.as_ref() else {
            return;
        };
        if !resource.id().same_client_as(&focused.id()) {
            return;
        }
        let became_sensitive = {
            let Some(instance) = self
                .instances
                .iter_mut()
                .find(|instance| instance.resource == *resource)
            else {
                return;
            };

            let mut became_sensitive = false;
            match request {
                zwp_text_input_v3::Request::Enable => instance.pending_enabled = Some(true),
                zwp_text_input_v3::Request::Disable => instance.pending_enabled = Some(false),
                zwp_text_input_v3::Request::SetContentType { hint, purpose } => {
                    instance.pending_sensitive = Some(is_sensitive_content(hint, purpose));
                }
                zwp_text_input_v3::Request::Commit => {
                    instance.serial = instance.serial.wrapping_add(1);
                    if let Some(enabled) = instance.pending_enabled.take() {
                        instance.enabled = enabled;
                        instance.sensitive = false;
                    }
                    if let Some(sensitive) = instance.pending_sensitive.take() {
                        became_sensitive = sensitive && !instance.sensitive;
                        instance.sensitive = sensitive;
                    }
                }
                zwp_text_input_v3::Request::Destroy => {}
                zwp_text_input_v3::Request::SetSurroundingText { .. }
                | zwp_text_input_v3::Request::SetTextChangeCause { .. }
                | zwp_text_input_v3::Request::SetCursorRectangle { .. } => {}
                _ => unreachable!("unknown text-input-v3 request"),
            }
            became_sensitive
        };
        if became_sensitive {
            self.clear_preedit();
        }
    }

    fn remove(&mut self, resource: &ZwpTextInputV3) {
        self.instances
            .retain(|instance| instance.resource != *resource);
    }
}

impl GlobalDispatch<ZwpTextInputManagerV3, (), BabydraState> for BabydraState {
    fn bind(
        _: &mut BabydraState,
        _: &DisplayHandle,
        _: &Client,
        resource: New<ZwpTextInputManagerV3>,
        _: &(),
        data_init: &mut DataInit<'_, BabydraState>,
    ) {
        data_init.init(resource, ());
    }
}

impl Dispatch<ZwpTextInputManagerV3, (), BabydraState> for BabydraState {
    fn request(
        state: &mut BabydraState,
        _: &Client,
        _: &ZwpTextInputManagerV3,
        request: zwp_text_input_manager_v3::Request,
        _: &(),
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, BabydraState>,
    ) {
        if let zwp_text_input_manager_v3::Request::GetTextInput { id, seat: _ } = request {
            let resource = data_init.init(id, ());
            state.wayland.seat.text_input.add(resource);
        }
    }
}

impl Dispatch<ZwpTextInputV3, (), BabydraState> for BabydraState {
    fn request(
        state: &mut BabydraState,
        _: &Client,
        resource: &ZwpTextInputV3,
        request: zwp_text_input_v3::Request,
        _: &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, BabydraState>,
    ) {
        state.wayland.seat.text_input.request(resource, request);
    }

    fn destroyed(
        state: &mut BabydraState,
        _: smithay::reexports::wayland_server::backend::ClientId,
        resource: &ZwpTextInputV3,
        _: &(),
    ) {
        state.wayland.seat.text_input.remove(resource);
    }
}

#[cfg(test)]
mod tests {
<<<<<<< HEAD
    use smithay::{
        reexports::{
            wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::{
                ContentHint, ContentPurpose,
            },
            wayland_server::WEnum,
        },
=======
    use smithay::reexports::{
        wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::{
            ContentHint, ContentPurpose,
        },
        wayland_server::WEnum,
>>>>>>> refs/remotes/origin/main
    };

    use super::{is_sensitive_content, preedit_cursor};

    #[test]
    fn preedit_cursor_tracks_end_of_composed_text() {
        assert_eq!(preedit_cursor(""), 0);
        assert_eq!(preedit_cursor("h"), 1);
        assert_eq!(preedit_cursor("hoa"), 3);
        assert_eq!(preedit_cursor("hoà"), 4);
    }

    #[test]
    fn password_and_pin_purposes_are_sensitive() {
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Password)
        ));
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Pin)
        ));
    }

    #[test]
    fn sensitive_data_hint_is_sensitive_even_with_normal_purpose() {
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::SensitiveData),
            WEnum::Value(ContentPurpose::Normal)
        ));
    }

    #[test]
    fn normal_and_terminal_fields_still_allow_composition() {
        assert!(!is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Normal)
        ));
        assert!(!is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Terminal)
        ));
    }
}
