#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus_config_macro::client;
use dioxus_core::prelude::*;
use dioxus_vdom::AttributeValue::Text;
use dioxus_vdom::{current_scope_id, use_drop};
use time::OffsetDateTime;

pub use dioxus_attributes;

#[path = "accordion.rs"]
#[allow(non_snake_case)]
pub mod Accordion;
#[path = "alert.rs"]
#[allow(non_snake_case)]
pub mod Alert;
#[path = "alert_dialog.rs"]
#[allow(non_snake_case)]
pub mod AlertDialog;
#[path = "aspect_ratio.rs"]
#[allow(non_snake_case)]
pub mod AspectRatio;
#[path = "attachment.rs"]
#[allow(non_snake_case)]
pub mod Attachment;
#[path = "audio_player.rs"]
#[allow(non_snake_case)]
pub mod AudioPlayer;
#[path = "avatar.rs"]
#[allow(non_snake_case)]
pub mod Avatar;
#[path = "breadcrumb.rs"]
#[allow(non_snake_case)]
pub mod Breadcrumb;
#[path = "bubble.rs"]
#[allow(non_snake_case)]
pub mod Bubble;
#[path = "calendar.rs"]
#[allow(non_snake_case)]
pub mod Calendar;
#[path = "carousel.rs"]
#[allow(non_snake_case)]
pub mod Carousel;
#[path = "chart.rs"]
#[allow(non_snake_case)]
pub mod Chart;
#[path = "checkbox.rs"]
#[allow(non_snake_case)]
pub mod Checkbox;
#[path = "collapsible.rs"]
#[allow(non_snake_case)]
pub mod Collapsible;
#[path = "color_picker.rs"]
#[allow(non_snake_case)]
pub mod ColorPicker;
#[path = "combobox/mod.rs"]
#[allow(non_snake_case)]
pub mod Combobox;
#[path = "command.rs"]
#[allow(non_snake_case)]
pub mod Command;
#[path = "context_menu.rs"]
#[allow(non_snake_case)]
pub mod ContextMenu;
#[path = "data_grid/mod.rs"]
#[allow(non_snake_case)]
pub mod DataGrid;
#[path = "date_picker.rs"]
#[allow(non_snake_case)]
pub mod DatePicker;
#[path = "description_list.rs"]
#[allow(non_snake_case)]
pub mod DescriptionList;
#[path = "dialog.rs"]
#[allow(non_snake_case)]
pub mod Dialog;
#[path = "diff.rs"]
#[allow(non_snake_case)]
pub mod Diff;
#[path = "dock.rs"]
#[allow(non_snake_case)]
pub mod Dock;
#[path = "drag_and_drop_list.rs"]
#[allow(non_snake_case)]
pub mod DragAndDropList;
#[path = "drawer.rs"]
#[allow(non_snake_case)]
pub mod Drawer;
#[path = "editor.rs"]
#[allow(non_snake_case)]
pub mod Editor;
#[path = "field.rs"]
#[allow(non_snake_case)]
pub mod Field;
#[path = "fieldset.rs"]
#[allow(non_snake_case)]
pub mod Fieldset;
#[path = "grid_layout.rs"]
#[allow(non_snake_case)]
pub mod GridLayout;
#[path = "hover_card.rs"]
#[allow(non_snake_case)]
pub mod HoverCard;
#[path = "image.rs"]
#[allow(non_snake_case)]
pub mod Image;
#[path = "kbd.rs"]
#[allow(non_snake_case)]
pub mod Kbd;
#[path = "label.rs"]
#[allow(non_snake_case)]
pub mod Label;
#[path = "list.rs"]
#[allow(non_snake_case)]
pub mod List;
#[path = "markdown.rs"]
#[allow(non_snake_case)]
pub mod Markdown;
#[path = "marker.rs"]
#[allow(non_snake_case)]
pub mod Marker;
#[path = "dropdown_menu.rs"]
#[allow(non_snake_case)]
pub mod Menu;
#[path = "menubar.rs"]
#[allow(non_snake_case)]
pub mod Menubar;
#[path = "message.rs"]
#[allow(non_snake_case)]
pub mod Message;
#[path = "message_scroller.rs"]
#[allow(non_snake_case)]
pub mod MessageScroller;
#[path = "meter.rs"]
#[allow(non_snake_case)]
pub mod Meter;
#[path = "navbar.rs"]
#[allow(non_snake_case)]
pub mod Navbar;
#[path = "number_field.rs"]
#[allow(non_snake_case)]
pub mod NumberField;
#[path = "otp_input.rs"]
#[allow(non_snake_case)]
pub mod OtpInput;
#[path = "pdf_viewer.rs"]
#[allow(non_snake_case)]
pub mod PdfViewer;
#[path = "popover.rs"]
#[allow(non_snake_case)]
pub mod Popover;
#[path = "progress.rs"]
#[allow(non_snake_case)]
pub mod Progress;
#[path = "qr_code.rs"]
#[allow(non_snake_case)]
pub mod QrCode;
#[path = "questionnaire.rs"]
#[allow(non_snake_case)]
pub mod Questionnaire;
#[path = "radio_group.rs"]
#[allow(non_snake_case)]
pub mod RadioGroup;
#[path = "rating.rs"]
#[allow(non_snake_case)]
pub mod Rating;
#[path = "resizable.rs"]
#[allow(non_snake_case)]
pub mod Resizable;
#[path = "scroll_area.rs"]
#[allow(non_snake_case)]
pub mod ScrollArea;
#[path = "search_field.rs"]
#[allow(non_snake_case)]
pub mod SearchField;
#[path = "select/mod.rs"]
#[allow(non_snake_case)]
pub mod Select;
#[path = "separator.rs"]
#[allow(non_snake_case)]
pub mod Separator;
#[path = "settings.rs"]
#[allow(non_snake_case)]
pub mod Settings;
#[path = "slider.rs"]
#[allow(non_snake_case)]
pub mod Slider;
#[path = "sound.rs"]
#[allow(non_snake_case)]
pub mod Sound;
#[path = "spinner.rs"]
#[allow(non_snake_case)]
pub mod Spinner;
#[path = "status_bar.rs"]
#[allow(non_snake_case)]
pub mod StatusBar;
#[path = "stepper.rs"]
#[allow(non_snake_case)]
pub mod Stepper;
#[path = "switch.rs"]
#[allow(non_snake_case)]
pub mod Switch;
#[path = "tabs.rs"]
#[allow(non_snake_case)]
pub mod Tabs;
#[path = "tag_group.rs"]
#[allow(non_snake_case)]
pub mod TagGroup;
#[path = "text_view.rs"]
#[allow(non_snake_case)]
pub mod TextView;
#[path = "theme.rs"]
#[allow(non_snake_case)]
pub mod Theme;
#[path = "time_field.rs"]
#[allow(non_snake_case)]
pub mod TimeField;
#[path = "toast.rs"]
#[allow(non_snake_case)]
pub mod Toast;
#[path = "toggle.rs"]
#[allow(non_snake_case)]
pub mod Toggle;
#[path = "toggle_group.rs"]
#[allow(non_snake_case)]
pub mod ToggleGroup;
#[path = "toolbar.rs"]
#[allow(non_snake_case)]
pub mod Toolbar;
#[path = "tooltip.rs"]
#[allow(non_snake_case)]
pub mod Tooltip;
#[path = "tree_view.rs"]
#[allow(non_snake_case)]
pub mod TreeView;
#[path = "video_player.rs"]
#[allow(non_snake_case)]
pub mod VideoPlayer;
#[path = "virtual_list.rs"]
#[allow(non_snake_case)]
pub mod VirtualList;
#[path = "world_map.rs"]
#[allow(non_snake_case)]
pub mod WorldMap;
mod collection;
pub(crate) mod dom;
mod listbox;
mod move_interaction;
mod portal;
mod selectable;
mod selection;
pub(crate) mod r#virtual;
mod world_map_data;

/// Helper for Base UI boolean data attributes (renders empty attribute when true, omitted when false).
#[inline]
pub(crate) fn data_flag(active: bool) -> Option<&'static str> {
    active.then_some("")
}

/// Generate a runtime-unique id.
pub fn use_unique_id() -> Signal<String> {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    let initial_value = use_hook(|| {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("dxc-{id}")
    });

    let initial_value = dioxus_fullstack_core::use_server_cached(move || initial_value.clone());
    use_signal(|| initial_value)
}

// elements can only have one id, so prefer the user-provided one for aria wiring
fn use_id_or<T: Clone + PartialEq + 'static>(
    mut gen_id: Signal<T>,
    user_id: ReadSignal<Option<T>>,
) -> Memo<T> {
    let has_user_id = use_memo(move || user_id().is_some());

    use_effect(move || {
        if let Some(id) = user_id() {
            gen_id.set(id);
        }
    });

    use_memo(move || {
        if has_user_id() {
            user_id().unwrap()
        } else {
            gen_id.peek().clone()
        }
    })
}

/// A controlled-or-uncontrolled prop trio: external value signal,
/// fallback default signal, and change callback. Bundles the three
/// pieces that always travel together when forwarding props into
/// internal hooks like [`use_controlled`].
#[derive(Clone, Copy)]
pub(crate) struct Controlled<T: Clone + PartialEq + 'static> {
    pub(crate) value: ReadSignal<Option<T>>,
    pub(crate) default: ReadSignal<T>,
    pub(crate) on_change: Callback<T>,
}

/// Allows some state to be either controlled or uncontrolled.
pub fn use_controlled<T: Clone + PartialEq + 'static>(
    prop: ReadSignal<Option<T>>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>) {
    let mut internal_value = use_signal(|| prop.cloned().unwrap_or(default));
    let value = use_memo(move || prop.cloned().unwrap_or_else(&*internal_value));

    let set_value = use_callback(move |x: T| {
        if prop.peek().is_none() {
            internal_value.set(x.clone());
        }
        on_change.call(x);
    });

    (value, set_value)
}

/// Run some cleanup code when the component is unmounted if the effect was run.
fn use_effect_cleanup<F: FnOnce() + 'static>(#[allow(unused)] cleanup: F) {
    client!(dioxus_vdom::use_drop(cleanup))
}

/// Run some cleanup code when the component is unmounted if the effect was run.
fn use_effect_with_cleanup<F: FnMut() -> C + 'static, C: FnOnce() + 'static>(mut effect: F) {
    let mut cleanup = use_hook(|| CopyValue::new(None as Option<C>));
    use_effect(move || {
        if let Some(cleanup) = cleanup.take() {
            cleanup();
        }
        cleanup.set(Some(effect()));
    });
    client!(dioxus_vdom::use_drop(move || {
        if let Some(cleanup) = cleanup.take() {
            cleanup();
        }
    }))
}

/// A stack of escape listeners to allow only the top-most listener to be called.
#[derive(Clone)]
struct EscapeListenerStack(Rc<RefCell<Vec<ScopeId>>>);

fn use_global_escape_listener(mut on_escape: impl FnMut() + Clone + 'static) {
    let scope_id = current_scope_id();
    let stack = use_hook(move || {
        let stack: EscapeListenerStack = try_consume_context().unwrap_or_else(|| {
            dioxus_vdom::provide_root_context(EscapeListenerStack(Default::default()))
        });
        stack.0.borrow_mut().push(scope_id);
        stack
    });
    use_drop({
        let stack = stack.clone();
        move || {
            let mut stack = stack.0.borrow_mut();
            stack.retain(|id| *id != scope_id);
        }
    });
    use_global_keydown_listener("Escape", move || {
        let stack = stack.0.borrow();
        if stack.last() == Some(&scope_id) {
            on_escape();
        }
    });
}

fn use_global_keydown_listener(key: &'static str, on_match: impl FnMut() + Clone + 'static) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_document_keydown_listener(key, on_match.clone());
        move || drop(guard)
    });
}

/// Register a window-level keyboard shortcut without using `document::eval`.
///
/// When `require_ctrl_or_meta` is true, the callback only fires when Ctrl or Meta (Cmd) is held.
pub fn use_global_shortcut(
    key: &'static str,
    require_ctrl_or_meta: bool,
    on_match: impl FnMut() + Clone + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_window_shortcut_listener(key, require_ctrl_or_meta, on_match.clone());
        move || drop(guard)
    });
}

/// Trap keyboard Tab focus inside the element with `id` while `active` is true.
pub(crate) fn use_focus_trap(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = if active.cloned() {
            dom::FocusTrapGuard::activate(&id.cloned())
        } else {
            None
        };
        move || drop(guard)
    });
}

/// Light-dismiss when pointerdown/focusin lands outside the element with the given `id`.
/// `id` should be the id of the popover/dialog root that contains every "inside" element.
fn use_outside_dismiss(
    id: impl Readable<Target = String> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_outside_dismiss_listener(id.cloned(), on_dismiss.clone());
        move || drop(guard)
    });
}

#[derive(Clone, Copy)]
pub(crate) struct AnimatedOpen {
    render: Signal<bool>,
    mounted: Signal<Option<Rc<MountedData>>>,
}

impl AnimatedOpen {
    pub(crate) fn render(&self) -> bool {
        (self.render)()
    }

    pub(crate) fn onmounted(&self, data: Rc<MountedData>) {
        let mut mounted = self.mounted;
        mounted.set(Some(data));
    }
}

fn use_animated_open(open: impl Readable<Target = bool> + Copy + 'static) -> AnimatedOpen {
    // stay mounted while an exit animation runs, then unmount once it settles
    let mut show_in_dom = use_signal(|| open.cloned());
    let mut mounted: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut generation = use_hook(|| CopyValue::new(0u64));

    use_effect(move || {
        let current_gen = generation.with_mut(|g| {
            *g = g.wrapping_add(1);
            *g
        });
        if open.cloned() {
            show_in_dom.set(true);
        } else {
            let element = mounted.peek().clone();
            spawn(async move {
                if let Some(element) = element {
                    let _ = element.await_all_animations().await;
                }
                if !open.cloned() && generation() == current_gen {
                    show_in_dom.set(false);
                    mounted.set(None);
                }
            });
        }
    });

    AnimatedOpen {
        render: show_in_dom,
        mounted,
    }
}

/// The side where the content will be displayed relative to the trigger
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContentSide {
    /// The content will appear above the trigger
    Top,
    /// The content will appear to the right of the trigger
    Right,
    /// The content will appear below the trigger
    Bottom,
    /// The content will appear to the left of the trigger
    Left,
}

impl ContentSide {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

/// The alignment of the content relative to the trigger
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContentAlign {
    /// The content will be aligned to the start of the trigger
    Start,
    /// The content will be centered relative to the trigger
    Center,
    /// The content will be aligned to the end of the trigger
    End,
}

impl ContentAlign {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

pub(crate) trait LocalDateExt {
    /// A small extension method function to get the local date with a fallback to UTC date if this fails
    fn now_local_date() -> time::Date;
}

impl LocalDateExt for time::OffsetDateTime {
    fn now_local_date() -> time::Date {
        OffsetDateTime::now_local()
            .map(|x| x.date())
            .unwrap_or_else(|_| time::UtcDateTime::now().date())
    }
}

/// Merge multiple attribute vectors.
///
/// Rules:
/// - Later lists win for the same (name, namespace) pair.
/// - `class` is concatenated with a single space separator (trimmed); last wins for volatility flag.
/// - Other attributes are overwritten by the last occurrence.
///
/// TODO: event handler attributes are not merged/combined yet.
pub fn merge_attributes(mut lists: Vec<Vec<Attribute>>) -> Vec<Attribute> {
    let mut merged = Vec::new();
    for list in &mut lists {
        list.sort_by_key(|a| a.name);
    }
    let mut iters: Vec<_> = lists
        .into_iter()
        .map(|l| l.into_iter().peekable())
        .collect();

    loop {
        let min_name = iters
            .iter_mut()
            .filter_map(|it| it.peek().map(|a| a.name))
            .min();

        let Some(min_name) = min_name else {
            break;
        };

        let mut by_namespace: Vec<Attribute> = Vec::new();

        for iter in &mut iters {
            while iter.peek().map(|a| a.name) == Some(min_name) {
                let attr = iter.next().unwrap();
                if let Some(existing) = by_namespace
                    .iter_mut()
                    .find(|a| a.namespace == attr.namespace)
                {
                    if attr.name == "class" {
                        let was_volatile = existing.volatile;
                        *existing = match (&existing.value, &attr.value) {
                            (Text(a), Text(b)) => Attribute {
                                name: attr.name,
                                namespace: attr.namespace,
                                volatile: was_volatile || attr.volatile,
                                value: Text(join_class(a, b)),
                            },
                            _ => attr,
                        };
                    } else {
                        *existing = attr;
                    }
                } else {
                    by_namespace.push(attr);
                }
            }
        }

        merged.extend(by_namespace);
    }

    merged
}

fn join_class(a: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    if !a.is_empty() && !b.is_empty() {
        format!("{a} {b}")
    } else {
        format!("{a}{b}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attr(name: &'static str, value: &str) -> Attribute {
        Attribute {
            name,
            namespace: None,
            volatile: false,
            value: Text(value.to_string()),
        }
    }

    fn get_value(attr: &Attribute) -> &str {
        match &attr.value {
            Text(s) => s,
            _ => panic!("expected Text"),
        }
    }

    #[test]
    fn merge_empty_lists() {
        let result = merge_attributes(vec![]);
        assert!(result.is_empty());
    }

    #[test]
    fn merge_single_list() {
        let result = merge_attributes(vec![vec![attr("a", "1"), attr("b", "2")]]);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name, "a");
        assert_eq!(result[1].name, "b");
    }

    #[test]
    fn merge_preserves_sorted_order() {
        let result = merge_attributes(vec![
            vec![attr("a", "1"), attr("c", "3")],
            vec![attr("b", "2"), attr("d", "4")],
        ]);
        assert_eq!(result.len(), 4);
        assert_eq!(result[0].name, "a");
        assert_eq!(result[1].name, "b");
        assert_eq!(result[2].name, "c");
        assert_eq!(result[3].name, "d");
    }

    #[test]
    fn later_list_overwrites() {
        let result = merge_attributes(vec![vec![attr("a", "first")], vec![attr("a", "second")]]);
        assert_eq!(result.len(), 1);
        assert_eq!(get_value(&result[0]), "second");
    }

    #[test]
    fn class_attributes_are_merged() {
        let result = merge_attributes(vec![vec![attr("class", "foo")], vec![attr("class", "bar")]]);
        assert_eq!(result.len(), 1);
        assert_eq!(get_value(&result[0]), "foo bar");
    }

    #[test]
    fn class_merge_trims_whitespace() {
        let result = merge_attributes(vec![
            vec![attr("class", "  foo  ")],
            vec![attr("class", "  bar  ")],
        ]);
        assert_eq!(get_value(&result[0]), "foo bar");
    }

    #[test]
    fn class_merge_handles_empty() {
        let result = merge_attributes(vec![vec![attr("class", "")], vec![attr("class", "bar")]]);
        assert_eq!(get_value(&result[0]), "bar");
    }

    #[test]
    fn mixed_attributes() {
        let result = merge_attributes(vec![
            vec![attr("class", "a"), attr("id", "x")],
            vec![attr("class", "b"), attr("id", "y")],
        ]);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name, "class");
        assert_eq!(result[1].name, "id");
        assert_eq!(get_value(&result[0]), "a b");
        assert_eq!(get_value(&result[1]), "y");
    }

    #[test]
    fn unsorted_input_still_works() {
        let result = merge_attributes(vec![
            vec![attr("z", "1"), attr("a", "2")],
            vec![attr("m", "3")],
        ]);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].name, "a");
        assert_eq!(result[1].name, "m");
        assert_eq!(result[2].name, "z");
    }

    #[test]
    fn volatile_flag_preserved_on_class_merge() {
        let mut a1 = attr("class", "foo");
        a1.volatile = true;
        let a2 = attr("class", "bar");

        let result = merge_attributes(vec![vec![a1], vec![a2]]);
        assert!(result[0].volatile);
    }

    #[test]
    fn namespaced_select_renders_in_dioxus_08() {
        use crate::Select;
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Select::Root::<String> {
                    Select::Trigger {
                        Select::Value { placeholder: "Pick one" }
                        Select::Icon { "v" }
                    }
                    Select::Popup {
                        Select::Group {
                            Select::GroupLabel { "Fruits" }
                            Select::Item::<String> {
                                index: 0usize,
                                value: "apple",
                                "Apple"
                                Select::ItemIndicator { "*" }
                            }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("Pick one"));
        assert!(html.contains(r#"aria-hidden="true""#));
    }

    #[test]
    fn namespaced_dialog_popover_menu_tabs_tooltip_render_in_dioxus_08() {
        use crate::{Checkbox, Dialog, Menu, Popover, Switch, Tabs, Tooltip};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Dialog::Root {
                    Dialog::Trigger { "Open Dialog" }
                    Dialog::Backdrop {}
                    Dialog::Popup {
                        Dialog::Title { "Title" }
                        Dialog::Description { "Desc" }
                        Dialog::Close { "Close" }
                    }
                }
                Popover::Root {
                    Popover::Trigger { "Open Popover" }
                    Popover::Popup {
                        Popover::Title { "Pop" }
                        Popover::Description { "Details" }
                        Popover::Close { "Done" }
                    }
                }
                Menu::Root {
                    Menu::Trigger { "Menu" }
                    Menu::Popup {
                        Menu::Item::<String> { index: 0usize, value: "a".to_string(), "Item A" }
                    }
                }
                Tabs::Root {
                    default_value: "one".to_string(),
                    Tabs::List {
                        Tabs::Tab { index: 0usize, value: "one".to_string(), "Tab 1" }
                    }
                    Tabs::Panel { index: 0usize, value: "one".to_string(), "Panel 1" }
                }
                Tooltip::Root {
                    Tooltip::Trigger { "Hover" }
                    Tooltip::Popup { "Tip" }
                }
                Checkbox::Root {
                    Checkbox::Indicator { "x" }
                }
                Switch::Root {
                    Switch::Thumb {}
                }
            }
        }

        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Open Dialog"));
        assert!(html.contains("Open Popover"));
        assert!(html.contains("Tab 1"));
        assert!(html.contains("Panel 1"));
        assert!(html.contains("data-unchecked"));
    }

    #[test]
    fn all_remaining_26_families_render_in_dioxus_08() {
        use crate::{
            Accordion, AlertDialog, AspectRatio, Avatar, Calendar, Collapsible, ColorPicker,
            Combobox, ContextMenu, DatePicker, DragAndDropList, HoverCard, Label, Menubar, Navbar,
            Progress, RadioGroup, ScrollArea, Separator, Slider, TagGroup, Toast, Toggle,
            ToggleGroup, Toolbar, VirtualList,
        };
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Accordion::Root {
                    Accordion::Item {
                        index: 0usize,
                        default_open: true,
                        Accordion::Trigger { "Section 1" }
                        Accordion::Panel { "Accordion Body" }
                    }
                }
                AlertDialog::Root {
                    default_open: true,
                    AlertDialog::Popup {
                        AlertDialog::Title { "Confirm" }
                        AlertDialog::Description { "Are you sure?" }
                        AlertDialog::Actions {
                            AlertDialog::Close { "Cancel" }
                            AlertDialog::Action { "OK" }
                        }
                    }
                }
                AspectRatio::Root { ratio: 16.0 / 9.0, "Video" }
                Avatar::Root {
                    Avatar::Image { src: "/avatar.png", alt: "User" }
                    Avatar::Fallback { "JD" }
                }
                Calendar::Root {
                    Calendar::View {
                        Calendar::Header {
                            Calendar::Navigation {
                                Calendar::PreviousMonthButton { "<" }
                                Calendar::MonthTitle {}
                                Calendar::NextMonthButton { ">" }
                            }
                        }
                        Calendar::Grid {}
                    }
                }
                Collapsible::Root {
                    default_open: true,
                    Collapsible::Trigger { "More" }
                    Collapsible::Panel { "Expanded" }
                }
                ColorPicker::Root {
                    ColorPicker::Area {
                        ColorPicker::Track {}
                        ColorPicker::Thumb {
                            ColorPicker::SaturationInput {}
                            ColorPicker::ValueInput {}
                        }
                    }
                }
                Combobox::Root::<String> {
                    Combobox::Input {}
                    Combobox::Popup {
                        Combobox::Item::<String> { index: 0usize, value: "one".to_string(), "One" }
                        Combobox::Empty { "No results" }
                    }
                }
                ContextMenu::Root {
                    ContextMenu::Trigger { "Right click" }
                    ContextMenu::Popup {
                        ContextMenu::Item { index: 0usize, value: "copy".to_string(), "Copy" }
                    }
                }
                DatePicker::Root {
                    DatePicker::Popover {
                        DatePicker::Input {
                            DatePicker::InputValue {
                                DatePicker::YearSegment {}
                                DatePicker::Separator {}
                                DatePicker::MonthSegment {}
                                DatePicker::Separator {}
                                DatePicker::DaySegment {}
                            }
                        }
                    }
                }
                DragAndDropList::Root {
                    items: vec![rsx! { "Row 1" }],
                    DragAndDropList::Instructions {}
                    DragAndDropList::LiveRegion {}
                    DragAndDropList::Items {
                        aria_label: "List".to_string(),
                        DragAndDropList::Item { index: 0usize, "Row 1" }
                    }
                }
                HoverCard::Root {
                    HoverCard::Trigger { "Hover me" }
                    HoverCard::Popup { "Card details" }
                }
                Label::Root { html_for: "field", "Field Label" }
                Menubar::Root {
                    Menubar::Menu {
                        index: 0usize,
                        Menubar::Trigger { "File" }
                        Menubar::Popup {
                            Menubar::Item { index: 0usize, value: "new".to_string(), "New" }
                        }
                    }
                }
                Navbar::Root {
                    Navbar::Nav {
                        index: 0usize,
                        Navbar::Trigger { "Docs" }
                        Navbar::Popup {
                            Navbar::Item { index: 0usize, value: "guide".to_string(), to: "/guide", "Guide" }
                        }
                    }
                }
                Progress::Root {
                    value: Some(50.0),
                    Progress::Indicator {}
                }
                RadioGroup::Root {
                    default_value: "a".to_string(),
                    RadioGroup::Item { index: 0usize, value: "a".to_string(), "Option A" }
                }
                ScrollArea::Root { "Scrollable" }
                Separator::Root {}
                Slider::Root {
                    Slider::Track {
                        Slider::Range {}
                        Slider::Thumb { index: 0usize }
                    }
                }
                TagGroup::Root::<String> {
                    TagGroup::Label { "Tags" }
                    TagGroup::List {
                        TagGroup::Item::<String> { index: 0usize, value: "rust".to_string(), "Rust" }
                        TagGroup::Empty { "Empty" }
                    }
                }
                Toast::Provider { "Toast Host" }
                Toggle::Root { default_pressed: true, "Bold" }
                ToggleGroup::Root {
                    ToggleGroup::Item { index: 0usize, "Left" }
                }
                Toolbar::Root {
                    Toolbar::Button { index: 0usize, "Cut" }
                    Toolbar::Separator {}
                }
                VirtualList::Root {
                    count: 2usize,
                    estimate_size: Callback::new(|_| 24u32),
                    render_item: Callback::new(|i: usize| rsx! { div { "Item {i}" } }),
                }
            }
        }

        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Section 1"));
        assert!(html.contains("Accordion Body"));
        assert!(html.contains("Confirm"));
        assert!(html.contains("Field Label"));
        assert!(html.contains("Option A"));
        assert!(html.contains("Rust"));
        assert!(html.contains("Toast Host"));
        assert!(html.contains(r#"data-state="on""#));
        assert!(html.contains("Bold"));
        assert!(html.contains("Cut"));
        assert!(html.contains("Scrollable"));
        assert!(html.contains("position: relative"));
    }

    #[test]
    fn compound_state_attributes_reflect_controlled_props() {
        use crate::{Checkbox, Dialog, Switch, Tabs};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Dialog::Root {
                    open: Some(true),
                    Dialog::Backdrop {}
                    Dialog::Popup {
                        Dialog::Title { "Open Dialog" }
                        Dialog::Description { "Visible body" }
                    }
                }
                Switch::Root {
                    default_checked: true,
                    Switch::Thumb {}
                }
                Checkbox::Root {
                    default_checked: crate::Checkbox::CheckboxState::Checked,
                    Checkbox::Indicator { "ok" }
                }
                Tabs::Root {
                    default_value: "b".to_string(),
                    Tabs::List {
                        Tabs::Tab { index: 0usize, value: "a".to_string(), "A" }
                        Tabs::Tab { index: 1usize, value: "b".to_string(), "B" }
                    }
                    Tabs::Panel { index: 0usize, value: "a".to_string(), "Panel A" }
                    Tabs::Panel { index: 1usize, value: "b".to_string(), "Panel B" }
                }
            }
        }

        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Open Dialog"));
        assert!(html.contains("Visible body"));
        assert!(html.contains(r#"aria-checked="true""#));
        assert!(html.contains(r#"data-state="checked""#));
        assert!(html.contains("Panel B"));
    }

    #[test]
    fn batch1_six_new_families_render_and_bind_aria() {
        use crate::{Command, Field, Fieldset, Meter, NumberField, Resizable};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Fieldset::Root {
                    Fieldset::Legend { "Account" }
                    Field::Root {
                        invalid: true,
                        required: true,
                        Field::Label { "Username" }
                        Field::Control { placeholder: "ahsan" }
                        Field::Description { "Public handle" }
                        Field::Error { "Already taken" }
                    }
                }
                Meter::Root {
                    value: 75.0,
                    Meter::Label { "Disk" }
                    Meter::Value {}
                    Meter::Track {
                        Meter::Indicator {}
                    }
                }
                NumberField::Root {
                    default_value: Some(42.0),
                    min: Some(0.0),
                    max: Some(100.0),
                    NumberField::Group {
                        NumberField::Decrement { "-" }
                        NumberField::Input {}
                        NumberField::Increment { "+" }
                    }
                }
                Command::Root {
                    Command::Input { placeholder: "Search..." }
                    Command::List {
                        Command::Empty { "Nothing found" }
                        Command::Group {
                            Command::GroupLabel { "Quick Actions" }
                            Command::Item { value: "deploy", "Deploy App" }
                        }
                        Command::Separator {}
                    }
                }
                Resizable::Group {
                    default_sizes: vec![25.0, 75.0],
                    Resizable::Panel { index: 0, default_size: 25.0, "Explorer" }
                    Resizable::Handle { index: 0 }
                    Resizable::Panel { index: 1, default_size: 75.0, "Editor" }
                }
            }
        }

        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Account"));
        assert!(html.contains("Username"));
        assert!(html.contains("Public handle"));
        assert!(html.contains("Already taken"));
        assert!(html.contains(r#"aria-invalid="true""#));
        assert!(html.contains(r#"role="meter""#));
        assert!(html.contains("75%"));
        assert!(html.contains(r#"role="spinbutton""#));
        assert!(html.contains(r#"aria-valuenow="42""#));
        assert!(html.contains("Deploy App"));
        assert!(!html.contains("Nothing found"));
        assert!(html.contains(r#"role="separator""#));
        assert!(html.contains("Explorer"));
        assert!(html.contains("Editor"));
    }

    #[test]
    fn batch2_seven_new_families_render_and_bind_aria() {
        use crate::{Alert, Breadcrumb, Drawer, Kbd, OtpInput, Spinner, TreeView};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Alert::Root {
                    variant: Alert::AlertVariant::Destructive,
                    Alert::Title { "Error" }
                    Alert::Description { "Action failed" }
                }
                Breadcrumb::Root {
                    Breadcrumb::List {
                        Breadcrumb::Item { Breadcrumb::Link { href: "/", "Home" } }
                        Breadcrumb::Separator {}
                        Breadcrumb::Item { Breadcrumb::Page { "Docs" } }
                    }
                }
                Drawer::Root {
                    default_open: true,
                    Drawer::Trigger { "Open" }
                    Drawer::Backdrop {}
                    Drawer::Popup {
                        Drawer::Handle {}
                        Drawer::Title { "Drawer Title" }
                        Drawer::Description { "Drawer Desc" }
                        Drawer::Close { "Close" }
                    }
                }
                Kbd::Group {
                    Kbd::Root { "Ctrl" }
                    Kbd::Root { "K" }
                }
                OtpInput::Root {
                    length: 4,
                    default_value: "12".to_string(),
                    OtpInput::Group {
                        OtpInput::Slot { index: 0 }
                        OtpInput::Slot { index: 1 }
                        OtpInput::Slot { index: 2 }
                        OtpInput::Slot { index: 3 }
                    }
                }
                Spinner::Root { label: "Loading data" }
                TreeView::Root {
                    default_expanded: vec!["root".to_string()],
                    default_selected: vec!["leaf".to_string()],
                    TreeView::Item {
                        value: "root".to_string(),
                        TreeView::Trigger {
                            TreeView::Indicator {}
                            "Root Folder"
                        }
                        TreeView::Content {
                            TreeView::Item {
                                value: "leaf".to_string(),
                                TreeView::Trigger { "Leaf File" }
                            }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="alert""#));
        assert!(html.contains(r#"aria-label="Breadcrumb""#));
        assert!(html.contains(r#"aria-current="page""#));
        assert!(html.contains(r#"role="dialog""#));
        assert!(html.contains("Drawer Title"));
        assert!(html.contains("<kbd"));
        assert!(html.contains(r#"autocomplete="one-time-code""#));
        assert!(html.contains(r#"role="status""#));
        assert!(html.contains(r#"role="tree""#));
        assert!(html.contains("Leaf File"));
    }

    #[test]
    fn batch3_eight_new_families_render_and_bind_aria() {
        use crate::{
            Carousel, DescriptionList, Image, Rating, StatusBar, Stepper, Theme, TimeField,
        };
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                Theme::Provider {
                    default_mode: Theme::ThemeMode::Dark,
                    Theme::Toggle { "Toggle" }
                    Rating::Root {
                        default_value: 4.0,
                        Rating::Item { value: 1.0 }
                        Rating::Item { value: 2.0 }
                    }
                    Stepper::Root {
                        default_step: 1,
                        Stepper::Item {
                            index: 0,
                            Stepper::Trigger {
                                Stepper::Indicator {}
                                Stepper::Title { "Step 1" }
                            }
                        }
                        Stepper::Separator {}
                        Stepper::Item {
                            index: 1,
                            Stepper::Trigger {
                                Stepper::Indicator {}
                                Stepper::Title { "Step 2" }
                            }
                        }
                    }
                    TimeField::Root {
                        TimeField::Segment { kind: TimeField::TimeSegmentKind::Hour }
                        TimeField::Separator {}
                        TimeField::Segment { kind: TimeField::TimeSegmentKind::Minute }
                        TimeField::Period {}
                    }
                    Carousel::Root {
                        count: 2usize,
                        Carousel::Viewport {
                            Carousel::Track {
                                Carousel::Slide { index: 0, "First Slide" }
                                Carousel::Slide { index: 1, "Second Slide" }
                            }
                        }
                        Carousel::Previous {}
                        Carousel::Next {}
                        Carousel::Indicators {
                            Carousel::Indicator { index: 0 }
                            Carousel::Indicator { index: 1 }
                        }
                    }
                    DescriptionList::Root {
                        columns: 2,
                        DescriptionList::Item {
                            DescriptionList::Term { "Engine" }
                            DescriptionList::Details { "Dioxus 0.8" }
                        }
                    }
                    Image::Root {
                        Image::Img { src: "/pic.png", alt: "Preview" }
                        Image::Loading { "Loading image" }
                        Image::Fallback { "No image" }
                    }
                    StatusBar::Root {
                        StatusBar::Section {
                            align: StatusBar::StatusSectionAlign::Start,
                            StatusBar::Item { "Ready" }
                        }
                        StatusBar::Separator {}
                        StatusBar::Section {
                            align: StatusBar::StatusSectionAlign::End,
                            StatusBar::Item { "UTF-8" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-theme="dark""#));
        assert!(html.contains(r#"role="radiogroup""#));
        assert!(html.contains(r#"aria-current="step""#));
        assert!(html.contains(r#"role="spinbutton""#));
        assert!(html.contains(r#"aria-roledescription="carousel""#));
        assert!(html.contains("Dioxus 0.8"));
        assert!(html.contains("Loading image"));
        assert!(html.contains("UTF-8"));
    }

    #[test]
    fn batch4_six_ai_chat_families_render_and_bind_aria() {
        use crate::{Attachment, Bubble, Marker, Message, MessageScroller, Questionnaire};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            rsx! {
                MessageScroller::Root {
                    item_count: 2usize,
                    unread_count: 1usize,
                    MessageScroller::Viewport {
                        MessageScroller::List {
                            Message::Root {
                                role: Message::MessageRole::Assistant,
                                status: Message::MessageStatus::Streaming,
                                Message::Header {
                                    Message::Author { "Gemini" }
                                    Message::Timestamp { datetime: Some("2026-12-18T10:00:00Z".into()), "10:00" }
                                }
                                Message::Content {
                                    Bubble::Root {
                                        placement: Bubble::BubblePlacement::Start,
                                        streaming: true,
                                        Bubble::Content {
                                            "See docs "
                                            Marker::Root {
                                                variant: Marker::MarkerVariant::Citation,
                                                index: Some(1),
                                                interactive: true,
                                                Marker::Badge { "1" }
                                                Marker::Label { "dioxus.dev" }
                                            }
                                        }
                                        Bubble::Typing {}
                                    }
                                    Attachment::List {
                                        Attachment::Item {
                                            status: Attachment::AttachmentStatus::Uploading,
                                            Attachment::Name { "spec.pdf" }
                                            Attachment::Meta { "420 KB" }
                                            Attachment::Progress { value: 60.0 }
                                            Attachment::Remove {}
                                        }
                                    }
                                }
                                Message::Actions {
                                    Message::Action { aria_label: "Copy", "Copy" }
                                }
                            }
                        }
                    }
                    MessageScroller::JumpToBottom {}
                }
                Questionnaire::Root {
                    total_steps: 2usize,
                    Questionnaire::Header {
                        Questionnaire::Title { "Preferences" }
                        Questionnaire::Progress {}
                    }
                    Questionnaire::Step {
                        index: 0,
                        question_id: "framework".to_string(),
                        Questionnaire::Question { "Target platform?" }
                        Questionnaire::Option { value: "web".to_string(), "Web" }
                    }
                    Questionnaire::Navigation {
                        Questionnaire::Prev {}
                        Questionnaire::Next {}
                        Questionnaire::Submit {}
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="log""#));
        assert!(html.contains("1 new message"));
        assert!(html.contains(r#"data-role="assistant""#));
        assert!(html.contains(r#"data-streaming"#));
        assert!(html.contains("dioxus.dev"));
        assert!(html.contains("spec.pdf"));
        assert!(html.contains(r#"aria-valuenow="60""#));
        assert!(html.contains("Step 1 of 2"));
    }

    #[test]
    fn batch5_five_dev_tools_families_render_and_bind_aria() {
        use crate::{Chart, Diff, Editor, Settings, TextView};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            let series = vec![Chart::ChartSeries::new(
                "Latency",
                vec![
                    Chart::ChartPoint::new("P50", 12.0),
                    Chart::ChartPoint::new("P99", 44.0),
                ],
            )];
            let original = "let a = 1;\nlet b = 2;".to_string();
            let modified = "let a = 1;\nlet b = 3;".to_string();
            let source =
                "# Changelog\n\n- Added Batch 5\n\n```rust\nlet ok = true;\n```".to_string();
            let code = r#"fn main() {
    println!("hi");
}"#
            .to_string();
            rsx! {
                Chart::Root {
                    kind: Chart::ChartKind::Bar,
                    series,
                    Chart::Header { Chart::Title { "API Latency" } }
                    Chart::Canvas {}
                    Chart::Legend {}
                    Chart::Tooltip {}
                }
                Diff::Root {
                    original,
                    modified,
                    Diff::Header {
                        Diff::Title { "lib.rs" }
                        Diff::Stats {}
                        Diff::ModeToggle {}
                    }
                    Diff::Body {}
                }
                TextView::Root { source }
                Settings::Root {
                    default_section: "editor".to_string(),
                    Settings::Search {}
                    Settings::Sidebar {
                        Settings::NavItem { id: "editor".to_string(), "Editor" }
                    }
                    Settings::Content {
                        Settings::Section {
                            id: "editor".to_string(),
                            Settings::Group {
                                Settings::Item {
                                    keywords: "font size".to_string(),
                                    Settings::ItemTitle { "Font Size" }
                                    Settings::ItemDescription { "Controls editor text size." }
                                    Settings::ItemControl { "14px" }
                                }
                            }
                        }
                    }
                }
                Editor::Root {
                    default_value: code,
                    language: "rust".to_string(),
                    Editor::Toolbar { "main.rs" }
                    Editor::Body {
                        Editor::Gutter {}
                        Editor::Input {}
                    }
                    Editor::Status {}
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("API Latency"));
        assert!(html.contains(r#"data-chart-bar="P99""#));
        assert!(html.contains(r#"data-added="1""#));
        assert!(html.contains("Changelog"));
        assert!(html.contains("Font Size"));
        assert!(html.contains("Toggle fold line 1"));
        assert!(html.contains("Ln 3, Col 2"));
    }

    #[test]
    fn batch6_three_pro_layout_families_render_and_bind_aria() {
        use crate::{Dock, GridLayout, List};
        use dioxus::prelude::*;

        #[component]
        fn App() -> Element {
            let main_code = "fn main() {}".to_string();
            rsx! {
                Dock::Root {
                    Dock::Split {
                        id: "main-split".to_string(),
                        orientation: Dock::DockOrientation::Horizontal,
                        Dock::Pane {
                            id: "explorer".to_string(),
                            default_tab: "files".to_string(),
                            Dock::Header {
                                Dock::TabList {
                                    Dock::Tab { id: "files".to_string(), "Files" }
                                    Dock::CloseButton { tab_id: "files".to_string() }
                                }
                                Dock::ZoomButton {}
                            }
                            Dock::Panel { tab_id: "files".to_string(), "Workspace tree" }
                        }
                        Dock::Pane {
                            id: "editor".to_string(),
                            default_tab: "main".to_string(),
                            Dock::Header {
                                Dock::TabList {
                                    Dock::Tab { id: "main".to_string(), "main.rs" }
                                }
                                Dock::ZoomButton {}
                            }
                            Dock::Panel { tab_id: "main".to_string(), "{main_code}" }
                        }
                    }
                }
                GridLayout::Root {
                    columns: 12,
                    GridLayout::Item {
                        id: "cpu".to_string(),
                        default_col: 1,
                        default_row: 1,
                        default_col_span: 6,
                        default_row_span: 2,
                        GridLayout::Handle { "CPU Usage" }
                        GridLayout::ResizeHandle {}
                    }
                }
                List::Root {
                    default_value: Some("main.rs".to_string()),
                    List::Search {}
                    List::Content {
                        List::Section {
                            id: "pinned".to_string(),
                            List::SectionHeader { "Pinned" }
                            List::Item {
                                value: "main.rs".to_string(),
                                keywords: "rust entry".to_string(),
                                "main.rs"
                            }
                            List::SectionFooter { "1 file" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-dock-pane="explorer""#));
        assert!(html.contains("Workspace tree"));
        assert!(html.contains(r#"data-grid-item="cpu""#));
        assert!(html.contains(r#"data-col-span="6""#));
        assert!(html.contains(r#"data-list-item="main.rs""#));
        assert!(html.contains(r#"aria-selected="true""#));
    }

    #[test]
    fn wai_aria_contracts_tooltip_accordion_tabs_menubar_navbar() {
        #[component]
        fn App() -> Element {
            rsx! {
                // Closed tooltip must NOT emit dangling aria-describedby
                Tooltip::Root {
                    Tooltip::Trigger { "Closed tip" }
                    Tooltip::Popup { "Hidden tip" }
                }
                // Open tooltip MUST emit aria-describedby matching Popup id
                Tooltip::Root {
                    default_open: true,
                    Tooltip::Trigger { "Open tip" }
                    Tooltip::Popup { id: "tip-open-id".to_string(), "Visible tip" }
                }
                // Accordion Panel must have role="region" and aria-labelledby matching Trigger id
                Accordion::Root {
                    Accordion::Item {
                        index: 0,
                        default_open: true,
                        Accordion::Trigger { id: "acc-trig-1".to_string(), "Section 1" }
                        Accordion::Panel { "Section 1 Body" }
                    }
                }
                // Tabs List must declare aria-orientation and Tab must have an id
                Tabs::Root {
                    default_value: "one".to_string(),
                    horizontal: true,
                    Tabs::List {
                        Tabs::Tab { id: "tab-one".to_string(), value: "one".to_string(), index: 0usize, "One" }
                    }
                    Tabs::Panel { index: 0usize, value: "one".to_string(), "Panel One" }
                }
                // Menubar & Navbar triggers must have type="button", aria-haspopup="menu", aria-expanded
                Menubar::Root {
                    Menubar::Menu {
                        index: 0usize,
                        Menubar::Trigger { "File" }
                        Menubar::Popup {
                            Menubar::Item { index: 0usize, value: "new".to_string(), "New" }
                        }
                    }
                }
                Navbar::Root {
                    Navbar::Nav {
                        index: 0usize,
                        Navbar::Trigger { "Docs" }
                        Navbar::Popup {
                            Navbar::Item { index: 0usize, value: "intro".to_string(), to: "/", "Intro" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="region""#));
        assert!(html.contains(r#"aria-labelledby="acc-trig-1""#));
        assert!(html.contains(r#"id="acc-trig-1""#));
        assert!(html.contains(r#"aria-orientation="horizontal""#));
        assert!(html.contains(r#"id="tab-one""#));
        assert!(html.contains(r#"aria-haspopup="menu""#));
        assert!(html.contains(r#"aria-expanded="false""#));
        assert!(html.contains(r#"role="tooltip""#));
        // Only the open tooltip should carry aria-describedby (1 occurrence, not 2)
        assert_eq!(html.matches("aria-describedby=").count(), 1);
    }

    #[test]
    fn dropdown_menu_uses_wai_aria_menu_roles() {
        #[component]
        fn App() -> Element {
            rsx! {
                Menu::Root {
                    default_open: true,
                    Menu::Trigger { "Actions" }
                    Menu::Popup {
                        Menu::Item::<String> { value: "edit".to_string(), index: 0usize, "Edit" }
                    }
                }
            }
        }
        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"aria-haspopup="menu""#));
        assert!(html.contains(r#"role="menu""#));
        assert!(html.contains(r#"role="menuitem""#));
    }
}
