use animation::gtk::{play, AnimationGeneration, GenerationToken, GpuLayerBox};
use animation::{slide_in, slide_in_after, slide_out, Cancel, GpuFrame, PlayOptions};
use common::constants::topbar::POPOVER_SLIDE_DISTANCE;
use common::constants::visual::animation::{
    CONTEXT_MENU_ENTER_DURATION_MS, CONTEXT_MENU_EXIT_DURATION_MS, CONTEXT_MENU_ROW_DURATION_MS,
    CONTEXT_MENU_ROW_MAX_STAGGER_INDEX, CONTEXT_MENU_ROW_SLIDE_DISTANCE,
    CONTEXT_MENU_ROW_STAGGER_MS,
};
use common::SlideDirection;
use gtk4::prelude::*;
use gtk4::{Box, Popover, Widget};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
struct GenerationCancel {
    generation: AnimationGeneration,
    token: GenerationToken,
}

impl Cancel for GenerationCancel {
    fn is_cancelled(&self) -> bool {
        !self.generation.is_current(self.token)
    }
}

#[derive(Clone)]
struct MotionEntry {
    popover: Popover,
    explicit_content: Option<Widget>,
    generation: AnimationGeneration,
    is_exiting: Rc<Cell<bool>>,
}

fn set_layer_hidden(layer: &GpuLayerBox) {
    let mut frame = GpuFrame::default();
    frame.opacity = 0.0;
    layer.set_frame(frame);
}

fn reset_layer(widget: &Widget) {
    if let Some(layer) = widget.downcast_ref::<GpuLayerBox>() {
        layer.reset_frame();
    } else {
        widget.set_opacity(1.0);
    }
}

fn ensure_gpu_layer(popover: &Popover) -> Option<GpuLayerBox> {
    let child = popover.child()?;
    if let Some(layer) = child.downcast_ref::<GpuLayerBox>() {
        return Some(layer.clone());
    }
    let halign = child.halign();
    let valign = child.valign();
    let hexpand = child.hexpands();
    let vexpand = child.vexpands();
    popover.set_child(gtk4::Widget::NONE);
    let layer = GpuLayerBox::new(&child);
    layer.set_halign(halign);
    layer.set_valign(valign);
    layer.set_hexpand(hexpand);
    layer.set_vexpand(vexpand);
    popover.set_child(Some(&layer));
    Some(layer)
}

fn motion_content(popover: &Popover) -> Option<Widget> {
    ensure_gpu_layer(popover)
        .map(|layer| layer.upcast::<Widget>())
        .or_else(|| popover.child())
}

impl MotionEntry {
    fn content_widget(&self) -> Option<Widget> {
        self.explicit_content
            .clone()
            .or_else(|| motion_content(&self.popover))
    }
}

thread_local! {
    static MOTION_STATES: RefCell<Vec<MotionEntry>> = const { RefCell::new(Vec::new()) };
    static BEFORE_ANIMATION_HOOK: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

pub fn set_before_animation_hook(hook: impl Fn() + 'static) {
    BEFORE_ANIMATION_HOOK.with(|slot| *slot.borrow_mut() = Some(Rc::new(hook)));
}

fn notify_before_animation() {
    let hook = BEFORE_ANIMATION_HOOK.with(|slot| slot.borrow().clone());
    if let Some(hook) = hook {
        hook();
    }
}

fn register_motion(
    popover: &Popover,
    explicit_content: Option<Widget>,
    generation: &AnimationGeneration,
    is_exiting: &Rc<Cell<bool>>,
) {
    MOTION_STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(existing) = states.iter_mut().find(|entry| &entry.popover == popover) {
            existing.explicit_content = explicit_content;
            existing.generation = generation.clone();
            existing.is_exiting = is_exiting.clone();
        } else {
            states.push(MotionEntry {
                popover: popover.clone(),
                explicit_content,
                generation: generation.clone(),
                is_exiting: is_exiting.clone(),
            });
        }
    });
}

fn unregister_motion(popover: &Popover) {
    MOTION_STATES.with(|states| {
        states
            .borrow_mut()
            .retain(|entry| &entry.popover != popover);
    });
}

fn motion_state(popover: &Popover) -> Option<MotionEntry> {
    MOTION_STATES.with(|states| {
        states
            .borrow()
            .iter()
            .find(|entry| &entry.popover == popover)
            .cloned()
    })
}

pub fn is_popover_exiting(popover: &Popover) -> bool {
    motion_state(popover).is_some_and(|entry| entry.is_exiting.get())
}

pub fn cancel_exiting_popovers(except: Option<&Popover>) {
    notify_before_animation();
    let exiting = MOTION_STATES.with(|states| {
        states
            .borrow()
            .iter()
            .filter(|entry| {
                entry.is_exiting.get() && except.is_none_or(|other| &entry.popover != other)
            })
            .cloned()
            .collect::<Vec<_>>()
    });
    for entry in exiting {
        entry.is_exiting.set(false);
        entry.generation.advance();
        if let Some(content) = entry.content_widget() {
            reset_layer(&content);
        }
        if entry.popover.is_visible() {
            entry.popover.popdown();
        }
    }
}

pub fn attach_open_animation(popover: &Popover, content: &Box) {
    let generation = AnimationGeneration::new();
    let is_exiting = Rc::new(Cell::new(false));
    let layer = motion_content(popover);
    register_motion(popover, layer.clone(), &generation, &is_exiting);
    {
        let generation = generation.clone();
        let content = content.clone();
        let popover_map = popover.clone();
        let is_exiting = is_exiting.clone();
        popover.connect_map(move |_| {
            cancel_exiting_popovers(Some(&popover_map));
            is_exiting.set(false);
            let layer = motion_content(&popover_map);
            register_motion(&popover_map, layer.clone(), &generation, &is_exiting);
            play_open(&content, layer.as_ref(), &generation);
        });
    }
    {
        let generation = generation.clone();
        let content = content.clone();
        let popover_unmap = popover.clone();
        popover.connect_unmap(move |_| {
            is_exiting.set(false);
            generation.advance();
            if let Some(layer) = motion_content(&popover_unmap) {
                reset_layer(&layer);
            }
            content.set_opacity(1.0);
            for row in child_widgets(&content) {
                row.set_opacity(1.0);
            }
            unregister_motion(&popover_unmap);
        });
    }
}

pub fn attach_popover_motion(popover: &Popover) {
    let generation = AnimationGeneration::new();
    let is_exiting = Rc::new(Cell::new(false));
    register_motion(popover, None, &generation, &is_exiting);
    {
        let generation = generation.clone();
        let popover_map = popover.clone();
        let is_exiting = is_exiting.clone();
        popover.connect_map(move |_| {
            cancel_exiting_popovers(Some(&popover_map));
            is_exiting.set(false);
            register_motion(&popover_map, None, &generation, &is_exiting);
            if let Some(content) = motion_content(&popover_map) {
                play_popover_enter(&content, &generation);
            }
        });
    }
    {
        let generation = generation.clone();
        let popover_unmap = popover.clone();
        popover.connect_unmap(move |_| {
            is_exiting.set(false);
            generation.advance();
            if let Some(content) = popover_unmap.child() {
                reset_layer(&content);
            }
            unregister_motion(&popover_unmap);
        });
    }
}

pub fn popdown_popover_animated(popover: &Popover) {
    if !popover.is_visible() {
        return;
    }
    match motion_state(popover) {
        Some(entry) => {
            if entry.is_exiting.get() {
                return;
            }
            let Some(content) = entry.content_widget() else {
                popover.popdown();
                return;
            };
            entry.is_exiting.set(true);
            let is_exiting = entry.is_exiting.clone();
            let popover = popover.clone();
            play_popover_exit(&content, &entry.generation, move || {
                is_exiting.set(false);
                popover.popdown();
            });
        }
        None => popover.popdown(),
    }
}

pub fn play_popover_enter(content: &Widget, generation: &AnimationGeneration) {
    let guard = generation.begin();
    if let Some(layer) = content.downcast_ref::<GpuLayerBox>() {
        set_layer_hidden(layer);
    } else {
        content.set_opacity(0.0);
    }
    let cancelled = content.clone();
    play(
        content,
        slide_in(
            SlideDirection::Down,
            POPOVER_SLIDE_DISTANCE,
            Duration::from_millis(CONTEXT_MENU_ENTER_DURATION_MS),
        ),
        PlayOptions::new()
            .cancel(guard)
            .on_cancel(move || reset_layer(&cancelled)),
    );
}

pub fn play_popover_exit(
    content: &Widget,
    generation: &AnimationGeneration,
    on_complete: impl FnOnce() + 'static,
) {
    let guard = generation.begin();
    let guard_complete = guard.clone();
    let start_opacity = content
        .downcast_ref::<GpuLayerBox>()
        .map_or_else(|| content.opacity(), |layer| layer.frame().opacity);
    let cancelled = content.clone();
    play(
        content,
        slide_out(
            SlideDirection::Down,
            POPOVER_SLIDE_DISTANCE,
            start_opacity,
            Duration::from_millis(CONTEXT_MENU_EXIT_DURATION_MS),
        ),
        PlayOptions::new()
            .on_complete(move || {
                if !guard_complete.is_cancelled() {
                    on_complete();
                }
            })
            .on_cancel(move || reset_layer(&cancelled))
            .cancel(guard),
    );
}

fn play_open(content: &Box, layer: Option<&Widget>, generation: &AnimationGeneration) {
    let token = generation.advance();
    if let Some(layer) = layer {
        play_enter(layer, generation, token);
    } else {
        play_enter(content.upcast_ref(), generation, token);
    }
    for (index, row) in child_widgets(content).into_iter().enumerate() {
        play_row(&row, index, generation, token);
    }
}

fn play_enter(content: &Widget, generation: &AnimationGeneration, token: GenerationToken) {
    if let Some(layer) = content.downcast_ref::<GpuLayerBox>() {
        set_layer_hidden(layer);
    } else {
        content.set_opacity(0.0);
    }
    let cancelled = content.clone();
    play(
        content,
        slide_in(
            SlideDirection::Down,
            POPOVER_SLIDE_DISTANCE,
            Duration::from_millis(CONTEXT_MENU_ENTER_DURATION_MS),
        ),
        PlayOptions::new()
            .cancel(GenerationCancel {
                generation: generation.clone(),
                token,
            })
            .on_cancel(move || reset_layer(&cancelled)),
    );
}

fn play_row(row: &Widget, index: usize, generation: &AnimationGeneration, token: GenerationToken) {
    row.set_opacity(0.0);
    let delay = row_delay(index);
    let cancelled = row.clone();
    play(
        row,
        slide_in_after(
            SlideDirection::Down,
            CONTEXT_MENU_ROW_SLIDE_DISTANCE,
            delay,
            Duration::from_millis(CONTEXT_MENU_ROW_DURATION_MS),
        ),
        PlayOptions::new()
            .cancel(GenerationCancel {
                generation: generation.clone(),
                token,
            })
            .on_cancel(move || cancelled.set_opacity(1.0)),
    );
}

fn row_delay(index: usize) -> Duration {
    Duration::from_millis(
        index.min(CONTEXT_MENU_ROW_MAX_STAGGER_INDEX) as u64 * CONTEXT_MENU_ROW_STAGGER_MS,
    )
}

fn child_widgets(content: &Box) -> Vec<Widget> {
    let mut children = Vec::new();
    let mut child = content.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        children.push(widget);
    }
    children
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_delay_grows_with_the_row_index_until_the_cap() {
        assert_eq!(row_delay(0), Duration::ZERO);
        assert_eq!(
            row_delay(1),
            Duration::from_millis(CONTEXT_MENU_ROW_STAGGER_MS)
        );
        assert_eq!(
            row_delay(100),
            Duration::from_millis(
                CONTEXT_MENU_ROW_MAX_STAGGER_INDEX as u64 * CONTEXT_MENU_ROW_STAGGER_MS
            )
        );
    }

    #[test]
    fn generation_cancel_tracks_the_current_token() {
        let generation = AnimationGeneration::new();
        let token = generation.advance();
        let cancel = GenerationCancel {
            generation: generation.clone(),
            token,
        };

        assert!(!cancel.is_cancelled());
        generation.advance();
        assert!(cancel.is_cancelled());
    }
}
