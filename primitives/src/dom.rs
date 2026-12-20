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

/// Clamp a fixed-position anchor `(x, y)` so a popup of size `(width, height)`
/// stays inside `(viewport_w, viewport_h)` with `margin` pixels of padding when
/// it would otherwise overflow. Coordinates that already fit are returned unchanged.
#[allow(dead_code)]
pub(crate) fn clamp_point_to_viewport(
    x: i32,
    y: i32,
    width: f64,
    height: f64,
    viewport_w: f64,
    viewport_h: f64,
    margin: i32,
) -> (i32, i32) {
    if width <= 0.0 || height <= 0.0 || viewport_w <= 0.0 || viewport_h <= 0.0 {
        return (x, y);
    }
    let margin = margin.max(0);
    let max_x = (viewport_w - width - margin as f64).floor() as i32;
    let max_y = (viewport_h - height - margin as f64).floor() as i32;

    let clamped_x = if max_x < margin {
        margin
    } else if x > max_x {
        max_x
    } else if x < 0 {
        margin
    } else {
        x
    };

    let clamped_y = if max_y < margin {
        margin
    } else if y > max_y {
        max_y
    } else if y < 0 {
        margin
    } else {
        y
    };

    (clamped_x, clamped_y)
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

    /// Clamp a fixed-positioned element's `(x, y)` to the current viewport bounds.
    /// Returns `Some((cx, cy))` only when the coordinates need adjustment.
    pub(crate) fn clamp_fixed_position_to_viewport(
        element_id: &str,
        x: i32,
        y: i32,
        margin: i32,
    ) -> Option<(i32, i32)> {
        let win = window()?;
        let doc = win.document()?;
        let el = doc.get_element_by_id(element_id)?;
        let rect = el.get_bounding_client_rect();
        let viewport_w = win.inner_width().ok()?.as_f64()?;
        let viewport_h = win.inner_height().ok()?.as_f64()?;
        let (cx, cy) = super::clamp_point_to_viewport(
            x,
            y,
            rect.width(),
            rect.height(),
            viewport_w,
            viewport_h,
            margin,
        );
        if (cx, cy) != (x, y) {
            Some((cx, cy))
        } else {
            None
        }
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

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
mod imp {
    //! Security-hardened Desktop/Mobile WebView DOM bridge.
    //!
    //! Security invariants:
    //! - Every JS snippet is a `&'static str` constant (zero string interpolation / zero JS injection).
    //! - All dynamic parameters (IDs, keys, booleans, scroll offsets) are passed strictly via
    //!   `eval.send(...)` JSON payloads and read via `await dioxus.recv()`.
    //! - Element lookups use `document.getElementById(id)` only (never `querySelector` on user IDs
    //!   and never `innerHTML`).
    //! - Every listener/trap registers a cleanup callback under a monotonic token in
    //!   `window.__dxUiCleanups` and detaches on Rust `Drop`.

    use super::ImageLoadStatus;
    use dioxus_vdom::{spawn, Task};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_CLEANUP_ID: AtomicU64 = AtomicU64::new(1);

    fn next_cleanup_id() -> u64 {
        NEXT_CLEANUP_ID.fetch_add(1, Ordering::Relaxed)
    }

    const CLEANUP_JS: &str = r#"
        (async () => {
            const id = await dioxus.recv();
            const map = window.__dxUiCleanups;
            if (map && map.has(id)) {
                const fn = map.get(id);
                map.delete(id);
                try { fn(); } catch (_) {}
            }
        })();
    "#;

    fn run_cleanup(cleanup_id: u64) {
        let eval = dioxus_document::eval(CLEANUP_JS);
        let _ = eval.send(cleanup_id);
    }

    pub(crate) struct EventListenerGuard {
        cleanup_id: u64,
        task: Option<Task>,
    }

    impl Drop for EventListenerGuard {
        fn drop(&mut self) {
            if let Some(task) = self.task.take() {
                task.cancel();
            }
            run_cleanup(self.cleanup_id);
        }
    }

    pub(crate) struct ListenerGroup {
        cleanup_id: u64,
        task: Option<Task>,
    }

    impl Drop for ListenerGroup {
        fn drop(&mut self) {
            if let Some(task) = self.task.take() {
                task.cancel();
            }
            run_cleanup(self.cleanup_id);
        }
    }

    pub(crate) struct FocusTrapGuard {
        cleanup_id: u64,
    }

    impl Drop for FocusTrapGuard {
        fn drop(&mut self) {
            run_cleanup(self.cleanup_id);
        }
    }

    const FOCUS_TRAP_JS: &str = r#"
        (async () => {
            const { cleanupId, containerId } = await dioxus.recv();
            const container = document.getElementById(containerId);
            if (!container) return;
            const prev = document.activeElement instanceof HTMLElement ? document.activeElement : null;
            const selector = "a[href], input:not([type='hidden']), button, select, textarea, [tabindex]";
            const getFocusable = () =>
                Array.from(container.querySelectorAll(selector)).filter((el) => {
                    if (!(el instanceof HTMLElement)) return false;
                    if (el.hasAttribute("disabled")) return false;
                    const ti = el.getAttribute("tabindex");
                    if (ti !== null && parseInt(ti, 10) < 0) return false;
                    return el.offsetParent !== null || el === document.activeElement;
                });

            const focusables = getFocusable();
            if (focusables.length > 0 && !container.contains(document.activeElement)) {
                focusables[0].focus();
            }

            const onKeyDown = (e) => {
                if (e.key !== "Tab") return;
                const list = getFocusable();
                if (list.length === 0) return;
                const first = list[0];
                const last = list[list.length - 1];
                if (e.shiftKey) {
                    if (document.activeElement === first || !container.contains(document.activeElement)) {
                        e.preventDefault();
                        last.focus();
                    }
                } else if (document.activeElement === last || !container.contains(document.activeElement)) {
                    e.preventDefault();
                    first.focus();
                }
            };

            document.addEventListener("keydown", onKeyDown, true);
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                document.removeEventListener("keydown", onKeyDown, true);
                if (prev && prev.isConnected) {
                    prev.focus();
                }
            });
        })();
    "#;

    impl FocusTrapGuard {
        pub(crate) fn activate(container_id: &str) -> Option<Self> {
            let cleanup_id = next_cleanup_id();
            let eval = dioxus_document::eval(FOCUS_TRAP_JS);
            let _ = eval.send(serde_json::json!({
                "cleanupId": cleanup_id,
                "containerId": container_id,
            }));
            Some(Self { cleanup_id })
        }
    }

    const DOCUMENT_KEYDOWN_JS: &str = r#"
        (async () => {
            const { cleanupId, targetKey } = await dioxus.recv();
            const onKeyDown = (e) => {
                if (e.key === targetKey) {
                    e.preventDefault();
                    dioxus.send(true);
                }
            };
            document.addEventListener("keydown", onKeyDown, false);
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                document.removeEventListener("keydown", onKeyDown, false);
            });
        })();
    "#;

    pub(crate) fn add_document_keydown_listener(
        target_key: &'static str,
        mut on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        let cleanup_id = next_cleanup_id();
        let mut eval = dioxus_document::eval(DOCUMENT_KEYDOWN_JS);
        let _ = eval.send(serde_json::json!({
            "cleanupId": cleanup_id,
            "targetKey": target_key,
        }));
        let task = spawn(async move {
            while eval.recv::<bool>().await.is_ok() {
                on_match();
            }
        });
        Some(EventListenerGuard {
            cleanup_id,
            task: Some(task),
        })
    }

    const WINDOW_SHORTCUT_JS: &str = r#"
        (async () => {
            const { cleanupId, targetKey, requireCtrlOrMeta } = await dioxus.recv();
            const onKeyDown = (e) => {
                const modOk = !requireCtrlOrMeta || e.metaKey || e.ctrlKey;
                if (modOk && e.key === targetKey) {
                    e.preventDefault();
                    dioxus.send(true);
                }
            };
            window.addEventListener("keydown", onKeyDown, false);
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                window.removeEventListener("keydown", onKeyDown, false);
            });
        })();
    "#;

    pub(crate) fn add_window_shortcut_listener(
        target_key: &'static str,
        require_ctrl_or_meta: bool,
        mut on_match: impl FnMut() + 'static,
    ) -> Option<EventListenerGuard> {
        let cleanup_id = next_cleanup_id();
        let mut eval = dioxus_document::eval(WINDOW_SHORTCUT_JS);
        let _ = eval.send(serde_json::json!({
            "cleanupId": cleanup_id,
            "targetKey": target_key,
            "requireCtrlOrMeta": require_ctrl_or_meta,
        }));
        let task = spawn(async move {
            while eval.recv::<bool>().await.is_ok() {
                on_match();
            }
        });
        Some(EventListenerGuard {
            cleanup_id,
            task: Some(task),
        })
    }

    const OUTSIDE_DISMISS_JS: &str = r#"
        (async () => {
            const { cleanupId, rootId } = await dioxus.recv();
            const handler = (e) => {
                const root = document.getElementById(rootId);
                if (!root) return;
                if (e.target instanceof Node && !root.contains(e.target)) {
                    dioxus.send(true);
                }
            };
            document.addEventListener("pointerdown", handler, true);
            document.addEventListener("focusin", handler, true);
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                document.removeEventListener("pointerdown", handler, true);
                document.removeEventListener("focusin", handler, true);
            });
        })();
    "#;

    pub(crate) fn add_outside_dismiss_listener(
        root_id: String,
        mut on_dismiss: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        let cleanup_id = next_cleanup_id();
        let mut eval = dioxus_document::eval(OUTSIDE_DISMISS_JS);
        let _ = eval.send(serde_json::json!({
            "cleanupId": cleanup_id,
            "rootId": root_id,
        }));
        let task = spawn(async move {
            while eval.recv::<bool>().await.is_ok() {
                on_dismiss();
            }
        });
        Some(ListenerGroup {
            cleanup_id,
            task: Some(task),
        })
    }

    const OUTSIDE_SCROLL_LOCK_JS: &str = r#"
        (async () => {
            const { cleanupId, rootId } = await dioxus.recv();
            const handler = (e) => {
                const root = document.getElementById(rootId);
                if (!root) return;
                if (e.target instanceof Node && !root.contains(e.target)) {
                    e.preventDefault();
                }
            };
            document.addEventListener("wheel", handler, { capture: true, passive: false });
            document.addEventListener("touchmove", handler, { capture: true, passive: false });
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                document.removeEventListener("wheel", handler, true);
                document.removeEventListener("touchmove", handler, true);
            });
        })();
    "#;

    pub(crate) fn add_outside_scroll_lock(root_id: String) -> Option<ListenerGroup> {
        let cleanup_id = next_cleanup_id();
        let eval = dioxus_document::eval(OUTSIDE_SCROLL_LOCK_JS);
        let _ = eval.send(serde_json::json!({
            "cleanupId": cleanup_id,
            "rootId": root_id,
        }));
        Some(ListenerGroup {
            cleanup_id,
            task: None,
        })
    }

    const SYNC_CHECKBOX_JS: &str = r#"
        (async () => {
            const { id, checked, indeterminate } = await dioxus.recv();
            const el = document.getElementById(id);
            if (el instanceof HTMLInputElement) {
                el.checked = checked;
                el.indeterminate = indeterminate;
            }
        })();
    "#;

    pub(crate) fn sync_checkbox_input(id: &str, checked: bool, indeterminate: bool) {
        let eval = dioxus_document::eval(SYNC_CHECKBOX_JS);
        let _ = eval.send(serde_json::json!({
            "id": id,
            "checked": checked,
            "indeterminate": indeterminate,
        }));
    }

    pub(crate) fn check_image_complete(_id: &str, _expected_src: &str) -> ImageLoadStatus {
        ImageLoadStatus::Unsupported
    }

    pub(crate) fn visual_viewport_offset() -> (f64, f64) {
        (0.0, 0.0)
    }

    pub(crate) fn clamp_fixed_position_to_viewport(
        _element_id: &str,
        _x: i32,
        _y: i32,
        _margin: i32,
    ) -> Option<(i32, i32)> {
        None
    }

    const DRAG_DROP_JS: &str = r#"
        (async () => {
            const { cleanupId } = await dioxus.recv();
            const onDrop = () => dioxus.send("drop");
            const onEnd = () => dioxus.send("end");
            document.addEventListener("drop", onDrop, true);
            document.addEventListener("dragend", onEnd, true);
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                document.removeEventListener("drop", onDrop, true);
                document.removeEventListener("dragend", onEnd, true);
            });
        })();
    "#;

    pub(crate) fn add_document_drag_drop_listener(
        mut on_drop: impl FnMut() + 'static,
        mut on_end: impl FnMut() + 'static,
    ) -> Option<ListenerGroup> {
        let cleanup_id = next_cleanup_id();
        let mut eval = dioxus_document::eval(DRAG_DROP_JS);
        let _ = eval.send(serde_json::json!({ "cleanupId": cleanup_id }));
        let task = spawn(async move {
            while let Ok(kind) = eval.recv::<String>().await {
                if kind == "drop" {
                    on_drop();
                } else {
                    on_end();
                }
            }
        });
        Some(ListenerGroup {
            cleanup_id,
            task: Some(task),
        })
    }

    pub(crate) fn measure_scroll_container(_container_id: &str) -> Option<(u32, u32)> {
        None
    }

    const OBSERVE_SCROLL_JS: &str = r#"
        (async () => {
            const { cleanupId, containerId } = await dioxus.recv();
            const el = document.getElementById(containerId);
            if (!el) return;
            const emit = (kind) => {
                dioxus.send([kind, Math.max(0, Math.round(el.scrollTop)), Math.max(0, Math.round(el.clientHeight))]);
            };
            const onScroll = () => emit("scroll");
            const onResize = () => emit("resize");
            el.addEventListener("scroll", onScroll, { passive: true });
            window.addEventListener("resize", onResize, { passive: true });
            emit("resize");
            const map = (window.__dxUiCleanups = window.__dxUiCleanups || new Map());
            map.set(cleanupId, () => {
                el.removeEventListener("scroll", onScroll);
                window.removeEventListener("resize", onResize);
            });
        })();
    "#;

    pub(crate) fn observe_scroll_container(
        container_id: &str,
        mut on_scroll: impl FnMut(u32, u32) + 'static,
        mut on_resize: impl FnMut(u32, u32) + 'static,
    ) -> Option<ListenerGroup> {
        let cleanup_id = next_cleanup_id();
        let mut eval = dioxus_document::eval(OBSERVE_SCROLL_JS);
        let _ = eval.send(serde_json::json!({
            "cleanupId": cleanup_id,
            "containerId": container_id,
        }));
        let task = spawn(async move {
            while let Ok((kind, offset, viewport)) = eval.recv::<(String, u32, u32)>().await {
                if kind == "scroll" {
                    on_scroll(offset, viewport);
                } else {
                    on_resize(offset, viewport);
                }
            }
        });
        Some(ListenerGroup {
            cleanup_id,
            task: Some(task),
        })
    }

    const SET_SCROLL_TOP_JS: &str = r#"
        (async () => {
            const { containerId, scrollTop } = await dioxus.recv();
            const el = document.getElementById(containerId);
            if (el) {
                el.scrollTop = scrollTop;
            }
        })();
    "#;

    pub(crate) fn set_scroll_top(container_id: &str, scroll_top: u32) {
        let eval = dioxus_document::eval(SET_SCROLL_TOP_JS);
        let _ = eval.send(serde_json::json!({
            "containerId": container_id,
            "scrollTop": scroll_top,
        }));
    }
}

#[cfg(not(any(
    all(target_arch = "wasm32", target_os = "unknown"),
    feature = "desktop",
    feature = "mobile"
)))]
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

    pub(crate) fn clamp_fixed_position_to_viewport(
        _element_id: &str,
        _x: i32,
        _y: i32,
        _margin: i32,
    ) -> Option<(i32, i32)> {
        None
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

/// Returns `true` when document-level DOM outside-click listeners are unavailable
/// (e.g. Blitz Native / pure-Rust targets without `wasm32`, `desktop`, or `mobile`),
/// signaling overlay primitives to render a pure-Dioxus RSX dismiss backdrop.
pub(crate) const fn needs_rsx_outside_dismiss_backdrop() -> bool {
    !cfg!(any(
        target_arch = "wasm32",
        feature = "desktop",
        feature = "mobile"
    ))
}

#[cfg(test)]
mod tests {
    use super::clamp_point_to_viewport;

    #[test]
    fn keeps_coordinates_when_menu_fits_in_viewport() {
        assert_eq!(
            clamp_point_to_viewport(120, 300, 180.0, 140.0, 1280.0, 720.0, 8),
            (120, 300)
        );
    }

    #[test]
    fn clamps_right_and_bottom_overflow() {
        assert_eq!(
            clamp_point_to_viewport(1200, 680, 180.0, 140.0, 1280.0, 720.0, 8),
            (1092, 572)
        );
    }

    #[test]
    fn clamps_negative_coordinates_and_oversized_menus_to_margin() {
        assert_eq!(
            clamp_point_to_viewport(-20, -10, 180.0, 140.0, 1280.0, 720.0, 8),
            (8, 8)
        );
        assert_eq!(
            clamp_point_to_viewport(50, 50, 500.0, 400.0, 320.0, 300.0, 8),
            (8, 8)
        );
    }
}
