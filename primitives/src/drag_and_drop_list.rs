//! Defines the [`Root`] component and its sub-components.
use crate::collection::{collection_item, use_collection_provider, use_item, CollectionState};
use crate::{dom, use_unique_id};
use dioxus_core::prelude::*;
use dioxus_html::input_data::MouseButton;
use dioxus_vdom::spawn;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
enum DropPosition {
    Before,
    Undefined,
    After,
}

impl From<std::cmp::Ordering> for DropPosition {
    fn from(ord: std::cmp::Ordering) -> Self {
        match ord {
            std::cmp::Ordering::Less => Self::Before,
            std::cmp::Ordering::Equal => Self::Undefined,
            std::cmp::Ordering::Greater => Self::After,
        }
    }
}

fn sortable_item_key(children: &Element, index: usize) -> String {
    children
        .as_ref()
        .ok()
        .and_then(|vnode| vnode.key().map(str::to_owned))
        .unwrap_or_else(|| index.to_string())
}

#[cfg(test)]
mod key_tests {
    use super::*;

    #[test]
    fn preserves_explicit_key() {
        let key = "item";
        assert_eq!(sortable_item_key(&rsx! { div { key: "{key}" } }, 2), "item");
    }

    #[test]
    fn falls_back_to_index_without_key() {
        assert_eq!(sortable_item_key(&rsx! { div {} }, 2), "2");
        assert_eq!(sortable_item_key(&rsx! {}, 3), "3");
    }

    #[test]
    fn pointer_drop_target_resolves_upper_lower_and_out_of_bounds() {
        let rects = vec![(0, 100.0, 40.0), (1, 146.0, 40.0), (2, 192.0, 40.0)];
        assert_eq!(
            resolve_pointer_drop_target(50.0, &rects),
            Some((0, DropPosition::Before))
        );
        assert_eq!(
            resolve_pointer_drop_target(110.0, &rects),
            Some((0, DropPosition::Before))
        );
        assert_eq!(
            resolve_pointer_drop_target(130.0, &rects),
            Some((0, DropPosition::After))
        );
        assert_eq!(
            resolve_pointer_drop_target(160.0, &rects),
            Some((1, DropPosition::Before))
        );
        assert_eq!(
            resolve_pointer_drop_target(260.0, &rects),
            Some((2, DropPosition::After))
        );
        assert_eq!(resolve_pointer_drop_target(120.0, &[]), None);
    }
}

#[derive(Clone, PartialEq)]
struct SortableListItem {
    key: String,
    children: Element,
}

impl SortableListItem {
    fn new(children: Element, index: usize) -> Self {
        Self {
            key: sortable_item_key(&children, index),
            children,
        }
    }
}

/// Resolves the final insertion index from a hovered item and pointer position.
fn resolve_drop_index(from: usize, hovered: usize, position: DropPosition) -> usize {
    let slot = match position {
        DropPosition::Before | DropPosition::Undefined => hovered,
        DropPosition::After => hovered + 1,
    };

    if from < slot {
        slot - 1
    } else {
        slot
    }
}

/// Resolves whether the final insertion index is before or after the source item.
fn resolve_drop_position(from: usize, to: usize) -> DropPosition {
    to.cmp(&from).into()
}

/// Minimum vertical pointer travel (in CSS pixels) before a pointer-down
/// transitions into an active drag operation.
const POINTER_DRAG_THRESHOLD_PX: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct PointerDragState {
    pointer_id: i32,
    start_y: f64,
    activated: bool,
}

/// Resolves the hovered item index and drop half from `(index, top_y, height)`
/// client rects for pointer-capture dragging.
fn resolve_pointer_drop_target(
    cursor_y: f64,
    rects: &[(usize, f64, f64)],
) -> Option<(usize, DropPosition)> {
    if rects.is_empty() {
        return None;
    }
    let mut ordered: Vec<(usize, f64, f64)> = rects.to_vec();
    ordered.sort_by_key(|(idx, _, _)| *idx);

    for &(idx, top, height) in &ordered {
        let bottom = top + height;
        if cursor_y >= top && cursor_y <= bottom {
            let mid = top + height / 2.0;
            let pos = if cursor_y < mid {
                DropPosition::Before
            } else {
                DropPosition::After
            };
            return Some((idx, pos));
        }
    }

    if let Some(&(first_idx, first_top, _)) = ordered.first() {
        if cursor_y < first_top {
            return Some((first_idx, DropPosition::Before));
        }
    }
    ordered
        .last()
        .map(|&(last_idx, _, _)| (last_idx, DropPosition::After))
}

/// Context provided by [`Item`] to its children.
/// Use `use_context::<DragAndDropItemContext>()` to access the current item's index.
#[derive(Clone, Copy)]
pub struct DragAndDropItemContext {
    index: Signal<usize>,
}

impl DragAndDropItemContext {
    /// Returns the index of the current item in the list.
    pub fn index(&self) -> usize {
        (self.index)()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum DragState {
    Idle,
    Dragging {
        from: usize,
        to: Option<usize>,
        position: DropPosition,
    },
    Dropped {
        from: usize,
        to: usize,
    },
}

/// Context provided by [`Root`] to its descendants.
/// Use `use_context::<DragAndDropContext>()` to access list-level operations.
#[derive(Clone, Copy)]
pub struct DragAndDropContext {
    drag: Signal<DragState>,
    list_items: Signal<Vec<SortableListItem>>,
    focus: CollectionState,
    announcement: Signal<String>,
    item_refs: Signal<HashMap<usize, Rc<MountedData>>>,
    instructions_id: Signal<String>,
    on_reorder: Option<EventHandler<(usize, usize)>>,
}

impl DragAndDropContext {
    fn drag_from(&self) -> Option<usize> {
        match (self.drag)() {
            DragState::Idle => None,
            DragState::Dragging { from, .. } | DragState::Dropped { from, .. } => Some(from),
        }
    }

    fn drop_to(&self) -> Option<usize> {
        match (self.drag)() {
            DragState::Idle => None,
            DragState::Dragging { to, .. } => to,
            DragState::Dropped { to, .. } => Some(to),
        }
    }

    fn drop_position(&self) -> DropPosition {
        match (self.drag)() {
            DragState::Dragging { position, .. } => position,
            _ => DropPosition::Undefined,
        }
    }

    fn is_dragging(&self) -> bool {
        !matches!((self.drag)(), DragState::Idle)
    }

    fn start_drag(&mut self, index: usize) {
        self.drag.set(DragState::Dragging {
            from: index,
            to: None,
            position: DropPosition::Undefined,
        });
    }

    fn end_drag(&mut self) {
        let focus_target = self.drop_to().or(self.drag_from());
        self.set_focus(focus_target);
        self.drag.set(DragState::Idle);
    }

    fn cancel_drag(&mut self) {
        self.set_focus(self.drag_from());
        self.drag.set(DragState::Idle);
    }

    fn drag_over(&mut self, hovered: usize, position: DropPosition) {
        let DragState::Dragging { from, .. } = (self.drag)() else {
            return;
        };
        let resolved = resolve_drop_index(from, hovered, position);
        self.drag.set(DragState::Dragging {
            from,
            to: Some(resolved),
            position: resolve_drop_position(from, resolved),
        });
    }

    fn drop(&mut self) {
        let DragState::Dragging {
            from, to: Some(to), ..
        } = (self.drag)()
        else {
            return;
        };
        let mut list = (self.list_items)();
        if from >= list.len() || to > list.len() {
            self.drag.set(DragState::Idle);
            return;
        }
        let item = list.remove(from);
        let insert_idx = to.min(list.len());
        list.insert(insert_idx, item);
        self.list_items.set(list);
        self.drag.set(DragState::Dropped {
            from,
            to: insert_idx,
        });
        if from != insert_idx {
            if let Some(cb) = &self.on_reorder {
                cb.call((from, insert_idx));
            }
        }
    }

    /// Remove the item at the given index from the list.
    pub fn remove(&mut self, index: usize) {
        let mut list = (self.list_items)();
        if index < list.len() {
            list.remove(index);
            let new_len = list.len();
            self.item_refs.write().retain(|&idx, _| idx < new_len);
            let focus_target = new_len.checked_sub(1).map(|last| index.min(last));
            let focus_id =
                focus_target.and_then(|index| list.get(index).map(|item| item.key.clone()));
            self.list_items.set(list);
            self.focus.set_focus_key(focus_id);
            self.announcement.set(format!(
                "Removed item from position {}. {} items remaining",
                index + 1,
                new_len
            ));
        }
    }

    fn announce(&mut self, msg: String) {
        self.announcement.set(msg);
    }

    fn item_count(&self) -> usize {
        (self.list_items)().len()
    }

    fn is_focused(&self, index: usize) -> bool {
        self.focus.is_focused(index)
    }

    fn set_focus(&mut self, index: Option<usize>) {
        // Every sortable item carries a key, so resolve focus by key to stay
        // stable across reordering. An out-of-bounds (or `None`) index yields no
        // key, which clears focus rather than pointing at an invalid slot.
        let id =
            index.and_then(|index| (self.list_items)().get(index).map(|item| item.key.clone()));
        self.focus.set_focus_key(id);
    }

    fn focus_next(&mut self) {
        self.focus.focus_next();
    }

    fn focus_prev(&mut self) {
        self.focus.focus_prev();
    }

    fn move_up(&mut self, index: usize) {
        let DragState::Dragging { from, to, .. } = (self.drag)() else {
            return;
        };
        let len = (self.list_items)().len();
        if len == 0 {
            return;
        }
        let current = to.unwrap_or(index).min(len - 1);
        let new_to = current.checked_sub(1).unwrap_or(len - 1);
        self.drag.set(DragState::Dragging {
            from,
            to: Some(new_to),
            position: resolve_drop_position(from, new_to),
        });
    }

    fn move_down(&mut self, index: usize) {
        let DragState::Dragging { from, to, .. } = (self.drag)() else {
            return;
        };
        let len = (self.list_items)().len();
        if len == 0 {
            return;
        }
        let current = to.unwrap_or(index).min(len - 1);
        let new_to = (current + 1) % len;
        self.drag.set(DragState::Dragging {
            from,
            to: Some(new_to),
            position: resolve_drop_position(from, new_to),
        });
    }

    fn announce_move(&mut self, index: usize) {
        let pos = self.drop_to().unwrap_or(index) + 1;
        let count = self.item_count();
        self.announce(format!(
            "You have moved the item to position {pos} of {count}"
        ));
    }

    fn toggle_drag(&mut self, index: usize) {
        if self.is_dragging() {
            let from = self.drag_from().unwrap_or(index) + 1;
            let to = self.drop_to().unwrap_or(index) + 1;
            self.drop();
            self.end_drag();
            self.announce(format!(
                "You have dropped the item. It has moved from position {from} to position {to}"
            ));
        } else {
            let count = self.item_count();
            self.start_drag(index);
            self.drag_over(index, DropPosition::Undefined);
            self.announce(format!(
                "You have lifted an item in position {} of {count}",
                index + 1
            ));
        }
    }
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Items (labels) to be rendered.
    pub items: Vec<Element>,

    /// Accessible label for the list
    #[props(default)]
    pub aria_label: Option<String>,

    /// Optional callback invoked with `(from, to)` when an item is reordered.
    #[props(default)]
    pub on_reorder: Option<EventHandler<(usize, usize)>>,

    /// Additional attributes to apply to the list element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the list component.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Items`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ItemsProps {
    /// Accessible label for the list.
    pub aria_label: String,

    /// Additional attributes to apply to the inner list element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the inner list element.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Instructions`] component.
#[derive(Props, Clone, PartialEq)]
pub struct InstructionsProps {
    /// Additional attributes to apply to the instructions element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// The props for the [`LiveRegion`] component.
#[derive(Props, Clone, PartialEq)]
pub struct LiveRegionProps {
    /// Additional attributes to apply to the live region element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # Root
///
/// A list can be used to display content related to a single subject.
/// The content can consist of multiple elements of varying type and size.
/// Used when a user wants to change a collection order.
///
/// ## Example
///
/// ```rust
///use dioxus::prelude::*;
///use dioxus_primitives::DragAndDropList;
///#[component]
///pub fn Demo() -> Element {
///    let items = ["Item1", "Item2", "Item3"]
///        .map(|t| {
///            rsx! { {t} }
///        })
///        .to_vec();
///    rsx! {
///        DragAndDropList::Root { items }
///    }
///}
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let drag = use_signal(|| DragState::Idle);
    let list_items = use_signal(|| {
        props
            .items
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, item)| SortableListItem::new(item, index))
            .collect()
    });
    let announcement = use_signal(String::new);
    let focus = use_collection_provider(ReadSignal::new(Signal::new(true)));
    let item_refs = use_signal(HashMap::new);
    let instructions_id = use_unique_id();

    use_context_provider(move || DragAndDropContext {
        drag,
        list_items,
        focus,
        announcement,
        item_refs,
        instructions_id,
        on_reorder: props.on_reorder,
    });

    let label = props
        .aria_label
        .as_deref()
        .unwrap_or("Sortable list")
        .to_string();

    let children = props.children.unwrap_or_else(|| {
        rsx! {
            Instructions {}
            Items {
                aria_label: label,
            }
            LiveRegion {}
        }
    });

    rsx! {
        div {
            ..props.attributes,
            {children}
        }
    }
}

/// Return render data for the current sortable items.
pub fn use_drag_and_drop_list_items() -> Vec<DragAndDropListRenderItem> {
    let ctx: DragAndDropContext = use_context();
    (ctx.list_items)()
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            // Propagate any `key:` the caller set on the item's root element
            // through to the keyed sortable item fragment.

            DragAndDropListRenderItem {
                index,
                key: item.key,
                children: item.children,
            }
        })
        .collect()
}

/// The inner list element for sortable items.
#[component]
pub fn Items(props: ItemsProps) -> Element {
    let mut ctx: DragAndDropContext = use_context();
    let children = props.children.unwrap_or_else(|| {
        rsx! {
            for item in use_drag_and_drop_list_items() {
                Fragment {
                    key: "{item.key}",
                    DropIndicator {
                        index: item.index,
                        position: "before",
                    }
                    Item {
                        index: item.index,
                        item_key: item.key.clone(),
                        {item.children}
                    }
                    DropIndicator {
                        index: item.index,
                        position: "after",
                    }
                }
            }
        }
    });

    rsx! {
        ul {
            aria_label: "{props.aria_label}",
            aria_roledescription: "sortable list",
            aria_describedby: "{ctx.instructions_id}",
            ondragover: move |event: Event<DragData>| {
                // Drops can happen in the visual gaps between items. The
                // nearest item still owns target calculation, but the list
                // must accept the final drop for those gap targets.
                event.prevent_default();
                event.data_transfer().set_drop_effect("move");
            },
            ondrop: move |event: Event<DragData>| {
                event.prevent_default();
                ctx.drop();
            },
            ..props.attributes,
            {children}
        }
    }
}

/// Screen-reader instructions for keyboard sorting.
#[component]
pub fn Instructions(props: InstructionsProps) -> Element {
    let ctx: DragAndDropContext = use_context();
    rsx! {
        div {
            id: "{ctx.instructions_id}",
            style: "position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0,0,0,0);",
            ..props.attributes,
            "Press Enter to start reordering. Use Arrow keys to change position. Press Enter to confirm or Escape to cancel."
        }
    }
}

/// Live region for drag-and-drop announcements.
#[component]
pub fn LiveRegion(props: LiveRegionProps) -> Element {
    let ctx: DragAndDropContext = use_context();
    let announcement = (ctx.announcement)();

    rsx! {
        div {
            role: "status",
            aria_live: "assertive",
            aria_atomic: "true",
            style: "position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0,0,0,0);",
            ..props.attributes,
            "{announcement}"
        }
    }
}

/// The props for the [`ItemProps`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// The index of the item in the list
    pub index: usize,

    /// Stable identity for this item. Pass the same value as the item's
    /// `key:` when manually rendering sortable items.
    #[props(default)]
    pub item_key: Option<String>,

    /// Additional attributes to apply to the list item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the list item component.
    pub children: Element,
}

/// The props for the [`DropIndicator`] component.
#[derive(Props, Clone, PartialEq)]
pub struct DropIndicatorProps {
    /// The index of the item this indicator is adjacent to.
    pub index: usize,

    /// The indicator position relative to the item.
    pub position: &'static str,

    /// Additional attributes to apply to the drop indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Data for rendering a sortable list item.
#[derive(Clone, PartialEq)]
pub struct DragAndDropListRenderItem {
    /// The current index of this item.
    pub index: usize,

    /// The stable key for this item.
    pub key: String,

    /// The rendered item children.
    pub children: Element,
}

/// # Item
///
/// This component represents an individual draggable item in the dnd list.
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
///use dioxus::prelude::*;
///use dioxus_primitives::DragAndDropList;
///#[component]
///pub fn Demo() -> Element {
///    let items = ["Item1", "Item2", "Item3"]
///        .map(|t| {
///            rsx! { {t} }
///        })
///        .to_vec();
///    rsx! {
///        DragAndDropList::Root { items }
///    }
///}
/// ```
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx: DragAndDropContext = use_context();

    let index = props.index;
    let mut item_ctx = use_context_provider(move || DragAndDropItemContext {
        index: Signal::new(index),
    });
    if *item_ctx.index.peek() != index {
        item_ctx.index.set(index);
    }
    let index_signal = item_ctx.index;

    let item_key = props.item_key.clone();
    let item = use_item(collection_item(ctx.focus, index_signal).key(move || item_key.clone()));
    let mut collection_onmounted = item.onmounted();
    let mut item_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut pointer_drag: Signal<Option<PointerDragState>> = use_signal(|| None);

    let onkeydown = move |event: Event<KeyboardData>| {
        let key = event.key();

        match key {
            Key::Named(NamedKey::ArrowUp) => {
                event.prevent_default();
                if ctx.is_dragging() {
                    ctx.move_up(index);
                    ctx.announce_move(index);
                } else {
                    ctx.focus_prev();
                }
            }
            Key::Named(NamedKey::ArrowDown) => {
                event.prevent_default();
                if ctx.is_dragging() {
                    ctx.move_down(index);
                    ctx.announce_move(index);
                } else {
                    ctx.focus_next();
                }
            }
            Key::Named(NamedKey::Enter) => {
                event.prevent_default();
                ctx.toggle_drag(index);
            }
            Key::Character(ref c) if c == " " => {
                event.prevent_default();
                ctx.toggle_drag(index);
            }
            Key::Named(NamedKey::Escape) => {
                event.prevent_default();
                if ctx.is_dragging() {
                    let pos = ctx.drag_from().unwrap_or(index) + 1;
                    ctx.cancel_drag();
                    ctx.announce(format!(
                        "Movement cancelled. The item has returned to its starting position of {pos}"
                    ));
                }
            }
            Key::Named(NamedKey::Delete) | Key::Named(NamedKey::Backspace) => {
                event.prevent_default();
                if !ctx.is_dragging() {
                    ctx.remove(index);
                }
            }
            Key::Named(NamedKey::Home) => {
                event.prevent_default();
                if !ctx.is_dragging() {
                    ctx.set_focus(Some(0));
                }
            }
            Key::Named(NamedKey::End) => {
                event.prevent_default();
                if !ctx.is_dragging() {
                    ctx.set_focus(ctx.item_count().checked_sub(1));
                }
            }
            _ => {}
        };
    };

    let mut drag_guard = use_hook(|| CopyValue::new(None::<dom::ListenerGroup>));

    rsx! {
        li {
            aria_roledescription: "sortable item",
            draggable: "true",
            tabindex: item.tabindex,
            aria_grabbed: if ctx.drag_from().is_some_and(|from| from == index) { "true" } else { "false" },
            "data-is-grabbing": if ctx.drag_from().is_some_and(|from| from == index) { "true" },
            // Set when the drop target has returned to this item's starting slot —
            // i.e. dropping now would leave it in place. The primitive suppresses
            // the drop indicator in that case (no gap to point to), so styling
            // hooks off this attribute to surface the "stays here" state.
            "data-drop-at-origin": if ctx.drag_from().is_some_and(|from| from == index) && ctx.drop_to() == Some(index) { "true" },
            "data-drop-after": if ctx.drop_to() == Some(index) && ctx.drop_position() == DropPosition::After { "true" },
            "data-adjacent-drop": if (ctx.drop_to() == Some(index) && ctx.drop_position() == DropPosition::After)
                || (ctx.drop_to() == Some(index + 1) && ctx.drop_position() == DropPosition::Before)
            {
                "true"
            },
            "data-focus-visible": if ctx.is_focused(index) { "true" },
            onmounted: move |event| {
                let data = event.data();
                item_ref.set(Some(data.clone()));
                ctx.item_refs.write().insert(index, data);
                collection_onmounted(event);
            },
            onpointerdown: move |event: Event<PointerData>| {
                if !event.is_primary() {
                    return;
                }
                let ptype = event.pointer_type();
                // On Web (wasm32), mouse uses native HTML5 DnD (preserving
                // browser drag previews and existing synthetic DragEvent tests),
                // while touch/pen use pointer capture. On Blitz Native & Desktop,
                // pointer capture handles all primary pointers.
                if cfg!(target_arch = "wasm32") && ptype == "mouse" {
                    return;
                }
                if ptype == "mouse" && event.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                let pointer_id = event.pointer_id();
                pointer_drag.set(Some(PointerDragState {
                    pointer_id,
                    start_y: event.client_coordinates().y,
                    activated: false,
                }));
                if let Some(md) = item_ref() {
                    spawn(async move {
                        let _ = md.set_pointer_capture(pointer_id).await;
                    });
                }
            },
            onpointermove: move |event: Event<PointerData>| {
                let Some(mut state) = pointer_drag() else {
                    return;
                };
                if state.pointer_id != event.pointer_id() {
                    return;
                }
                let cursor_y = event.client_coordinates().y;
                if !state.activated {
                    if (cursor_y - state.start_y).abs() < POINTER_DRAG_THRESHOLD_PX {
                        return;
                    }
                    state.activated = true;
                    pointer_drag.set(Some(state));
                    ctx.start_drag(index);
                }

                let snapshot: Vec<(usize, Rc<MountedData>)> = ctx
                    .item_refs
                    .peek()
                    .iter()
                    .map(|(&idx, md)| (idx, md.clone()))
                    .collect();
                let mut drag_ctx = ctx;
                spawn(async move {
                    let mut rects = Vec::with_capacity(snapshot.len());
                    for (idx, md) in snapshot {
                        if let Ok(rect) = md.get_client_rect().await {
                            rects.push((idx, rect.origin.y, rect.size.height));
                        }
                    }
                    if let Some((target_idx, position)) =
                        resolve_pointer_drop_target(cursor_y, &rects)
                    {
                        drag_ctx.drag_over(target_idx, position);
                    }
                });
            },
            onpointerup: move |event: Event<PointerData>| {
                let Some(state) = pointer_drag() else {
                    return;
                };
                if state.pointer_id != event.pointer_id() {
                    return;
                }
                pointer_drag.set(None);
                let pointer_id = state.pointer_id;
                if let Some(md) = item_ref() {
                    spawn(async move {
                        let _ = md.release_pointer_capture(pointer_id).await;
                    });
                }
                if state.activated {
                    ctx.drop();
                    ctx.end_drag();
                }
            },
            onpointercancel: move |event: Event<PointerData>| {
                let Some(state) = pointer_drag() else {
                    return;
                };
                if state.pointer_id != event.pointer_id() {
                    return;
                }
                pointer_drag.set(None);
                let pointer_id = state.pointer_id;
                if let Some(md) = item_ref() {
                    spawn(async move {
                        let _ = md.release_pointer_capture(pointer_id).await;
                    });
                }
                if state.activated {
                    ctx.cancel_drag();
                }
            },
            onfocus: move |_| {
                if !ctx.is_dragging() {
                    ctx.set_focus(Some(index));
                }
            },
            ondragstart: move |event: Event<DragData>| {
                ctx.start_drag(index);
                event.data_transfer().set_effect_allowed("move");
                event.data_transfer().set_drop_effect("move");
                // Note: this is only for Firefox (without it, DnD won't work)
                let _ = event.data_transfer().set_data("text/html", "");
                let mut drop_ctx = ctx;
                let mut clear_on_drop = drag_guard;
                let mut clear_on_end = drag_guard;
                let guard = dom::add_document_drag_drop_listener(
                    move || {
                        drop_ctx.drop();
                        clear_on_drop.set(None);
                    },
                    move || {
                        clear_on_end.set(None);
                    },
                );
                drag_guard.set(guard);
            },
            ondragend: move |_| ctx.end_drag(),
            ondragover: move |event: Event<DragData>| {
                event.prevent_default();
                event.data_transfer().set_drop_effect("move");
                async move {
                    if let Some(md) = item_ref() {
                        let cursor_y = event.client_coordinates().y;
                        if let Ok(rect) = md.get_client_rect().await {
                            let mid_y = rect.origin.y + rect.size.height / 2.0;
                            let position = if cursor_y < mid_y {
                                DropPosition::Before
                            } else {
                                DropPosition::After
                            };
                            ctx.drag_over(index, position);
                        }
                    }
                }
            },
            //ondragleave: move |_| ctx.drop_to.set(None),
            onkeydown,
            ..props.attributes,
            {props.children}
        }
    }
}

/// The drop indicator rendered next to a sortable item.
#[component]
pub fn DropIndicator(props: DropIndicatorProps) -> Element {
    let ctx: DragAndDropContext = use_context();
    let render = ctx.drop_to().is_some_and(|to| to == props.index)
        && match props.position {
            "before" => ctx.drop_position() == DropPosition::Before,
            "after" => ctx.drop_position() == DropPosition::After,
            _ => false,
        };
    if !render {
        return rsx! {};
    }

    rsx! {
        div {
            "data-position": "{props.position}",
            ..props.attributes,
        }
    }
}
