//! Defines the [`Root`] component for rendering large lists with virtualization.

use std::collections::HashMap;

use crate::{dom, use_effect_with_cleanup};
use dioxus_core::prelude::*;
use dioxus_timers::sleep;
use dioxus_vdom::Task;
use std::time::Duration;

use crate::r#virtual::{
    compute_measurements, get_total_size, get_virtual_items, resize_item, set_scroll_offset,
    set_viewport_size, VirtualizerState, VirtualizerStateStoreExt,
};

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The total number of items in the list.
    pub count: ReadSignal<usize>,
    /// The amount of render buffer (in estimated row counts) above and below the viewport.
    #[props(default = ReadSignal::new(Signal::new(8)))]
    pub buffer: ReadSignal<usize>,
    /// Estimates the height of an item by index (used before measurement).
    /// For best scrollbar stability, return values close to actual heights.
    /// If not provided, uses adaptive estimation based on measured items.
    pub estimate_size: Option<Callback<usize, u32>>,
    /// Renders a single item by its absolute index.
    pub render_item: Callback<usize, Element>,
    /// Additional attributes to apply to the container element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # Root
///
/// The `Root` component virtualizes a large list by rendering only the visible slice plus a
/// configurable buffer. It supports dynamic row heights and keeps total scroll height with a
/// virtual canvas.
///
/// Each rendered item receives `aria-setsize` and `aria-posinset` attributes for accessibility,
/// allowing screen readers to announce the total list size even though only a subset of items
/// is present in the DOM.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::VirtualList;
///
/// #[derive(Clone, PartialEq)]
/// struct Row {
///     title: String,
/// }
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         VirtualList::Root {
///             count: 100usize,
///             buffer: 8usize,
///             // Optional: estimate height per item for smoother scrolling
///             // If omitted, uses adaptive estimation based on measured items
///             estimate_size: |_idx| 48,
///             render_item: move |idx: usize| rsx! {
///                 article { key: "{idx}", "Row {idx}" }
///             },
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component renders a container `div` with the class `dx-virtual-list-container`.
/// All user-provided `attributes` are spread onto the container element.
#[component]
pub fn Root(props: RootProps) -> Element {
    let RootProps {
        count,
        buffer,
        estimate_size,
        render_item,
        attributes,
    } = props;

    let container_id = crate::use_unique_id();

    // Create the Store — only holds mutable shared state
    let state: Store<VirtualizerState> = use_store(|| VirtualizerState {
        scroll_offset: 0,
        viewport_size: 0,
        is_scrolling: false,
        item_size_cache: HashMap::new(),
        scroll_adjustments: 0,
        stable_total_size: None,
        stable_measurement_count: None,
        deferred_adjustments: 0,
    });

    // Measurements as a memo — recomputes when count or item_size_cache change.
    // Read (not peeked) by the render body so the component re-renders when the
    // memo invalidates; peeking a dirty memo returns stale data (Memo::peek does
    // not check the dirty flag), which can yield out-of-bounds indices when
    // `count` shrinks between renders.
    let measurements: Memo<Vec<crate::r#virtual::types::VirtualItem>> = use_memo(move || {
        let count = count();
        let isc = state.item_size_cache();
        let item_size_cache = isc.read();
        let estimate_cb = estimate_size.as_ref().map(|c| move |i: usize| c(i));
        compute_measurements(
            count,
            &item_size_cache,
            estimate_cb.as_ref().map(|f| f as &dyn Fn(usize) -> u32),
        )
    });

    // Native container handle for non-DOM targets (e.g. Blitz Native)
    let mut container_ref: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);

    // Subscribe to scroll events via JS bridge (Web / Desktop / Mobile WebView)
    let mut scroll_end_task: Signal<Option<Task>> = use_signal(|| None);

    use_effect_with_cleanup(move || {
        let id = container_id.peek().clone();
        let mut last_state = CopyValue::new(None::<(u32, u32, bool)>);

        let mut publish = move |offset: u32, viewport: u32, scrolling: bool| {
            let next = (offset, viewport, scrolling);
            if last_state() == Some(next) {
                return;
            }
            last_state.set(Some(next));

            let correction = {
                let m = measurements.peek();
                set_scroll_offset(&state, &m, offset, scrolling)
            };
            set_viewport_size(&state, viewport);

            if let Some(delta) = correction {
                let new_scroll = (offset as i32 + delta).max(0) as u32;
                dom::set_scroll_top(&container_id.peek(), new_scroll);
                state.scroll_offset().set(new_scroll);
            }
        };

        if let Some((offset, viewport)) = dom::measure_scroll_container(&id) {
            publish(offset, viewport, false);
        }

        let mut publish_scroll = publish;
        let mut publish_resize = publish;
        let id_for_end = id.clone();

        let guard = dom::observe_scroll_container(
            &id,
            move |offset, viewport| {
                if let Some(prev) = scroll_end_task.write().take() {
                    prev.cancel();
                }
                publish_scroll(offset, viewport, true);

                let id_inner = id_for_end.clone();
                let mut publish_end = publish_scroll;
                let task = spawn(async move {
                    sleep(Duration::from_millis(600)).await;
                    scroll_end_task.set(None);
                    if let Some((off, vp)) = dom::measure_scroll_container(&id_inner) {
                        publish_end(off, vp, false);
                    }
                });
                scroll_end_task.set(Some(task));
            },
            move |offset, viewport| {
                publish_resize(offset, viewport, false);
            },
        );

        move || {
            if let Some(prev) = scroll_end_task.write().take() {
                prev.cancel();
            }
            drop(guard);
        }
    });

    let onresize = move |idx| {
        move |event: Event<ResizeData>| {
            let rect = event.data().get_content_box_size().unwrap_or_default();
            let measured = rect.height.max(1.0).round() as u32;

            let m = measurements.peek();
            let adjustment = resize_item(&state, &m, idx, measured);
            drop(m);

            if let Some(delta) = adjustment {
                let current = *state.scroll_offset().peek();
                let new_scroll = (current as i32 + delta).max(0) as u32;
                dom::set_scroll_top(&container_id.peek(), new_scroll);
            }
        }
    };

    let m = measurements.read();
    let virtual_items = get_virtual_items(&state, &m, buffer());
    let total_height = get_total_size(&state, &m);

    let top_offset = virtual_items.first().map(|item| item.start()).unwrap_or(0);
    let canvas_height = total_height.max(*state.viewport_size().peek());
    let set_size = count.to_string();

    rsx! {
        div {
            id: container_id,
            role: "list",
            tabindex: "0",
            onmounted: move |event| {
                container_ref.set(Some(event.data()));
            },
            onresize: move |event: Event<ResizeData>| {
                let rect = event.data().get_content_box_size().unwrap_or_default();
                let viewport = rect.height.max(0.0).round() as u32;
                if viewport > 0 && *state.viewport_size().peek() != viewport {
                    set_viewport_size(&state, viewport);
                }
            },
            onscroll: move |_| {
                if !dom::needs_rsx_outside_dismiss_backdrop() {
                    return;
                }
                if let Some(md) = container_ref() {
                    spawn(async move {
                        if let Ok(offset) = md.get_scroll_offset().await {
                            let scroll_y = offset.y.max(0.0).round() as u32;
                            let m = measurements.peek();
                            let _ = set_scroll_offset(&state, &m, scroll_y, false);
                        }
                    });
                }
            },
            ..attributes,

            div {
                style: "position: relative; height:{canvas_height}px; width: 100%;",
                div {
                    style: "position: absolute; inset: 0 auto auto 0; width: 100%; transform: translateY({top_offset}px); will-change: transform;",
                    {virtual_items.iter().map(move |item| {
                        let idx = item.index();

                        rsx! {
                            div {
                                key: "{item.key()}",
                                role: "listitem",
                                "data-virtual-index": "{idx}",
                                "aria-setsize": "{set_size}",
                                "aria-posinset": "{idx + 1}",
                                onresize: onresize(idx),
                                {render_item(idx)}
                            }
                        }
                    })}
                }
            }
        }
    }
}
