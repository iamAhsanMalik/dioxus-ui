//! Typed browser DOM utilities replacing `document::eval`.
//!
//! On `wasm32-unknown-unknown`, all operations use `web-sys` directly with RAII
//! listener cleanup on drop. On non-wasm targets (SSR, tests, native), these
//! compile to zero-cost no-op fallbacks.

/// Result of checking whether an `<img>` element already finished loading.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageLoadStatus {
    Pending,
    Loaded,
    Error,
    Unsupported,
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod imp {
    use super::ImageLoadStatus;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::{
        AddEventListenerOptions, Document, DragEvent, Element, Event, EventTarget,
        HtmlAnchorElement, HtmlElement, HtmlImageElement, HtmlInputElement, KeyboardEvent, Node,
        Window,
    };

    const FOCUSABLE_SELECTOR: &str =
        "a[href], input:not([type='hidden']), button, select, textarea, [tabindex]";

    fn window() -> Option<Window> {
        web_sys::window()
    }

    fn document() -> Option<Document> {
        window()?.document()
    }

    /// RAII handle that removes a DOM event listener when dropped.
    pub(crate) struct EventListenerGuard {
        target: EventTarget,
        event_type: &'static str,
        capture: bool,
        closure: Option<Closure<dyn FnMut(Event)>>,
    }

    impl EventListenerGuard {
        fn new(
            target: EventTarget,
            event_type: &'static str,
            capture: bool,
            passive: Option<bool>,
            handler: impl FnMut(Event) + 'static,
        ) -> Option<Self> {
            let closure = Closure::<dyn FnMut(Event)>::new(handler);
            let options = AddEventListenerOptions::new();
            options.set_capture(capture);
            if let Some(p) = passive {
                options.set_passive(p);
            }
            target
                .add_event_listener_with_callback_and_add_event_listener_options(
                    event_type,
                    closure.as_ref().unchecked_ref(),
                    &options,
                )
                .ok()?;

            Some(Self {
                target,
                event_type,
                capture,
                closure: Some(closure),
            })
        }
    }

    impl Drop for EventListenerGuard {
        fn drop(&mut self) {
            if let Some(closure) = self.closure.take() {
                let _ = self.target.remove_event_listener_with_callback_and_bool(
                    self.event_type,
                    closure.as_ref().unchecked_ref(),
                    self.capture,
                );
            }
        }
    }

    /// Holds one or more listener guards that all detach together on drop.
    pub(crate) struct ListenerGroup {
        _guards: Vec<EventListenerGuard>,
    }

    impl ListenerGroup {
        fn new(guards: Vec<EventListenerGuard>) -> Self {
            Self { _guards: guards }
        }
    }

    /// Attach a document-level keydown listener for a specific key name.
    pub(crate) fn add_document_keydown_listener(
        target_key: &'static str,
        mut on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        let target: EventTarget = document()?.into();
        EventListenerGuard::new(target, "keydown", false, None, move |evt| {
            if let Ok(kb) = evt.dyn_into::<KeyboardEvent>() {
                if kb.key() == target_key {
                    kb.prevent_default();
                    on_match();
                }
            }
        })
    }

    /// Attach a window-level keyboard shortcut listener (e.g. Cmd/Ctrl + key).
    pub(crate) fn add_window_shortcut_listener(
        target_key: &'static str,
        require_ctrl_or_meta: bool,
        mut on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        let target: EventTarget = window()?.into();
        EventListenerGuard::new(target, "keydown", false, None, move |evt| {
            if let Ok(kb) = evt.dyn_into::<KeyboardEvent>() {
                let modifier_ok = !require_ctrl_or_meta || kb.meta_key() || kb.ctrl_key();
                if modifier_ok && kb.key() == target_key {
                    kb.prevent_default();
                    on_match();
                }
            }
        })
    }

    /// Light-dismiss when pointerdown or focusin lands outside `root_id`.
    pub(crate) fn add_outside_dismiss_listener(
        root_id: String,
        on_dismiss: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        use std::cell::RefCell;
        use std::rc::Rc;

        let doc = document()?;
        let target: EventTarget = doc.clone().into();
        let cb = Rc::new(RefCell::new(on_dismiss));

        let make_handler = |doc: Document, root_id: String, cb: Rc<RefCell<dyn FnMut()>>| {
            move |evt: Event| {
                let Some(root) = doc.get_element_by_id(&root_id) else {
                    return;
                };
                let target_node = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
                if !root.contains(target_node.as_ref()) {
                    (cb.borrow_mut())();
                }
            }
        };

        let pointer_guard = EventListenerGuard::new(
            target.clone(),
            "pointerdown",
            true,
            None,
            make_handler(doc.clone(), root_id.clone(), cb.clone()),
        )?;
        let focus_guard = EventListenerGuard::new(
            target,
            "focusin",
            true,
            None,
            make_handler(doc, root_id, cb),
        )?;

        Some(ListenerGroup::new(vec![pointer_guard, focus_guard]))
    }

    /// Prevent wheel/touchmove scrolling outside `root_id`.
    pub(crate) fn add_outside_scroll_lock(root_id: String) -> Option<ListenerGroup> {
        let win = window()?;
        let doc = win.document()?;
        let target: EventTarget = win.into();

        let make_handler = |doc: Document, root_id: String| {
            move |evt: Event| {
                let is_inside = doc
                    .get_element_by_id(&root_id)
                    .map(|root| {
                        let target_node = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
                        root.contains(target_node.as_ref())
                    })
                    .unwrap_or(false);
                if !is_inside {
                    evt.prevent_default();
                }
            }
        };

        let wheel = EventListenerGuard::new(
            target.clone(),
            "wheel",
            true,
            Some(false),
            make_handler(doc.clone(), root_id.clone()),
        )?;
        let touchmove = EventListenerGuard::new(
            target,
            "touchmove",
            true,
            Some(false),
            make_handler(doc, root_id),
        )?;

        Some(ListenerGroup::new(vec![wheel, touchmove]))
    }

    fn is_focusable(el: &HtmlElement) -> bool {
        if el.tab_index() < 0
            || el.has_attribute("disabled")
            || el.has_attribute("hidden")
            || el.has_attribute("inert")
            || el.get_attribute("aria-hidden").as_deref() == Some("true")
        {
            return false;
        }
        if el
            .closest("[hidden], [aria-hidden='true'], [inert]")
            .ok()
            .flatten()
            .is_some()
        {
            return false;
        }
        match el.tag_name().as_str() {
            "A" => el
                .dyn_ref::<HtmlAnchorElement>()
                .map(|a| !a.href().is_empty() && a.rel() != "ignore")
                .unwrap_or(false),
            "INPUT" => el
                .dyn_ref::<HtmlInputElement>()
                .map(|i| i.type_() != "hidden")
                .unwrap_or(false),
            "BUTTON" | "SELECT" | "TEXTAREA" => true,
            _ => el.tab_index() >= 0,
        }
    }

    fn collect_focusable(container: &Element) -> Vec<HtmlElement> {
        let Ok(nodes) = container.query_selector_all(FOCUSABLE_SELECTOR) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for idx in 0..nodes.length() {
            if let Some(node) = nodes.item(idx) {
                if let Ok(el) = node.dyn_into::<HtmlElement>() {
                    if is_focusable(&el) {
                        out.push(el);
                    }
                }
            }
        }
        out
    }

    /// Pure-Rust focus trap that keeps Tab navigation inside a container and
    /// restores focus to the previously focused element on drop.
    pub(crate) struct FocusTrapGuard {
        restore_focus: Option<HtmlElement>,
        _keydown_guard: Option<EventListenerGuard>,
    }

    impl FocusTrapGuard {
        pub(crate) fn activate(container_id: &str) -> Option<Self> {
            let doc = document()?;
            let container = doc.get_element_by_id(container_id)?;
            let restore_focus = doc
                .active_element()
                .and_then(|el| el.dyn_into::<HtmlElement>().ok());

            // move focus to the first focusable child immediately
            let initial_focusables = collect_focusable(&container);
            if let Some(first) = initial_focusables.first() {
                let _ = first.focus();
            }

            let container_clone = container.clone();
            let doc_clone = doc.clone();
            let target: EventTarget = container.into();
            let keydown_guard =
                EventListenerGuard::new(target, "keydown", false, None, move |evt| {
                    let Ok(kb) = evt.dyn_into::<KeyboardEvent>() else {
                        return;
                    };
                    if kb.key() != "Tab" {
                        return;
                    }
                    let focusables = collect_focusable(&container_clone);
                    if focusables.is_empty() {
                        return;
                    }
                    kb.prevent_default();

                    let active = doc_clone.active_element();
                    let current_idx = active.as_ref().and_then(|act| {
                        focusables
                            .iter()
                            .position(|el| el.as_ref() as &Element == act)
                    });

                    let next_idx = if kb.shift_key() {
                        match current_idx {
                            Some(0) | None => focusables.len() - 1,
                            Some(i) => i - 1,
                        }
                    } else {
                        match current_idx {
                            Some(i) if i + 1 < focusables.len() => i + 1,
                            _ => 0,
                        }
                    };
                    let _ = focusables[next_idx].focus();
                });

            Some(Self {
                restore_focus,
                _keydown_guard: keydown_guard,
            })
        }
    }

    impl Drop for FocusTrapGuard {
        fn drop(&mut self) {
            if let Some(el) = self.restore_focus.take() {
                let _ = el.focus();
            }
        }
    }

    /// Sync a hidden `<input type="checkbox">` element's `checked` and `indeterminate` flags.
    pub(crate) fn sync_checkbox_input(id: &str, checked: bool, indeterminate: bool) {
        let Some(doc) = document() else {
            return;
        };
        let Some(el) = doc.get_element_by_id(id) else {
            return;
        };
        if let Ok(input) = el.dyn_into::<HtmlInputElement>() {
            input.set_checked(checked);
            input.set_indeterminate(indeterminate);
        }
    }

    /// Check if an `<img>` has already finished loading (e.g. from browser cache).
    pub(crate) fn check_image_complete(id: &str, expected_src: &str) -> ImageLoadStatus {
        let Some(doc) = document() else {
            return ImageLoadStatus::Unsupported;
        };
        let Some(el) = doc.get_element_by_id(id) else {
            return ImageLoadStatus::Pending;
        };
        let Ok(img) = el.dyn_into::<HtmlImageElement>() else {
            return ImageLoadStatus::Pending;
        };

        let attr_matches = img.get_attribute("src").as_deref() == Some(expected_src);
        let matches_expected =
            attr_matches || img.current_src() == expected_src || img.src() == expected_src;

        if !matches_expected || !img.complete() {
            ImageLoadStatus::Pending
        } else if img.natural_width() > 0 {
            ImageLoadStatus::Loaded
        } else {
            ImageLoadStatus::Error
        }
    }

    /// WebKit visual viewport offset for `position: fixed` coordinate correction.
    pub(crate) fn visual_viewport_offset() -> (f64, f64) {
        let Some(win) = window() else {
            return (0.0, 0.0);
        };
        let ua = win.navigator().user_agent().unwrap_or_default();
        let is_webkit = ua.contains("AppleWebKit") && !ua.contains("Chrome");
        if !is_webkit {
            return (0.0, 0.0);
        }
        win.visual_viewport()
            .map(|vv| (vv.offset_left(), vv.offset_top()))
            .unwrap_or((0.0, 0.0))
    }

    /// Attach document-level dragover/drop/dragend listeners for drag-and-drop lists.
    pub(crate) fn add_document_drag_drop_listener(
        mut on_drop: impl FnMut() + 'static,
        mut on_end: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        let target: EventTarget = document()?.into();

        let dragover = EventListenerGuard::new(target.clone(), "dragover", true, None, |evt| {
            evt.prevent_default();
            if let Ok(drag) = evt.dyn_into::<DragEvent>() {
                if let Some(dt) = drag.data_transfer() {
                    dt.set_drop_effect("move");
                }
            }
        })?;

        let drop_guard = EventListenerGuard::new(target.clone(), "drop", true, None, move |evt| {
            evt.prevent_default();
            on_drop();
        })?;

        let dragend = EventListenerGuard::new(target, "dragend", true, None, move |_| {
            on_end();
        })?;

        Some(ListenerGroup::new(vec![dragover, drop_guard, dragend]))
    }

    /// Measure container scroll offset and viewport height.
    pub(crate) fn measure_scroll_container(container_id: &str) -> Option<(u32, u32)> {
        let win = window()?;
        let doc = win.document()?;
        let container = doc.get_element_by_id(container_id)?;
        let scroll = container.scroll_top().max(0) as u32;
        let win_h = win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(600.0)
            .max(0.0) as u32;
        let client_h = container.client_height().max(0) as u32;
        let viewport = match client_h.min(win_h) {
            0 => 600,
            v => v,
        };
        Some((scroll, viewport))
    }

    /// Observe scroll on a container and resize on window.
    pub(crate) fn observe_scroll_container(
        container_id: &str,
        mut on_scroll: impl FnMut(u32, u32) + 'static,
        mut on_resize: impl FnMut(u32, u32) + 'static,
    ) -> Option<ListenerGroup> {
        let win = window()?;
        let doc = win.document()?;
        let container = doc.get_element_by_id(container_id)?;

        let id_scroll = container_id.to_string();
        let scroll_guard =
            EventListenerGuard::new(container.into(), "scroll", false, Some(true), move |_| {
                if let Some((offset, viewport)) = measure_scroll_container(&id_scroll) {
                    on_scroll(offset, viewport);
                }
            })?;

        let id_resize = container_id.to_string();
        let resize_guard =
            EventListenerGuard::new(win.into(), "resize", false, Some(true), move |_| {
                if let Some((offset, viewport)) = measure_scroll_container(&id_resize) {
                    on_resize(offset, viewport);
                }
            })?;

        Some(ListenerGroup::new(vec![scroll_guard, resize_guard]))
    }

    /// Synchronize a container's `scrollTop` directly without `document::eval`.
    pub(crate) fn set_scroll_top(container_id: &str, scroll_top: u32) {
        let Some(doc) = document() else {
            return;
        };
        if let Some(container) = doc.get_element_by_id(container_id) {
            container.set_scroll_top(scroll_top as i32);
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod imp {
    use super::ImageLoadStatus;

    pub(crate) struct EventListenerGuard;
    impl Drop for EventListenerGuard {
        fn drop(&mut self) {}
    }

    pub(crate) struct ListenerGroup;
    impl Drop for ListenerGroup {
        fn drop(&mut self) {}
    }

    pub(crate) struct FocusTrapGuard;
    impl Drop for FocusTrapGuard {
        fn drop(&mut self) {}
    }

    impl FocusTrapGuard {
        pub(crate) fn activate(_container_id: &str) -> Option<Self> {
            None
        }
    }

    pub(crate) fn add_document_keydown_listener(
        _target_key: &'static str,
        _on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        None
    }

    pub(crate) fn add_window_shortcut_listener(
        _target_key: &'static str,
        _require_ctrl_or_meta: bool,
        _on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        None
    }

    pub(crate) fn add_outside_dismiss_listener(
        _root_id: String,
        _on_dismiss: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        None
    }

    pub(crate) fn add_outside_scroll_lock(_root_id: String) -> Option<ListenerGroup> {
        None
    }

    pub(crate) fn sync_checkbox_input(_id: &str, _checked: bool, _indeterminate: bool) {}

    pub(crate) fn check_image_complete(_id: &str, _expected_src: &str) -> ImageLoadStatus {
        ImageLoadStatus::Unsupported
    }

    pub(crate) fn visual_viewport_offset() -> (f64, f64) {
        (0.0, 0.0)
    }

    pub(crate) fn add_document_drag_drop_listener(
        _on_drop: impl FnMut() + 'static,
        _on_end: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        None
    }

    pub(crate) fn measure_scroll_container(_container_id: &str) -> Option<(u32, u32)> {
        None
    }

    pub(crate) fn observe_scroll_container(
        _container_id: &str,
        _on_scroll: impl FnMut(u32, u32) + 'static,
        _on_resize: impl FnMut(u32, u32) + 'static,
    ) -> Option<ListenerGroup> {
        None
    }

    pub(crate) fn set_scroll_top(_container_id: &str, _scroll_top: u32) {}
}

pub(crate) use imp::*;
