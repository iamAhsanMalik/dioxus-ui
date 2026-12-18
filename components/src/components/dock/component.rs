use dioxus::prelude::*;
pub use dioxus_primitives::Dock::{decode_layout, encode_layout, DockLayoutState, DockOrientation};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, Dock as DockPrimitive};

#[css_module("/src/components/dock/style.css")]
pub struct Styles;

#[component]
pub fn Dock(mut props: DockPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_dock
        }),
        props.attributes,
    ]);
    DockPrimitive::Root(props)
}

#[component]
pub fn DockSplit(mut props: DockPrimitive::SplitProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_dock_split
        }),
        props.attributes,
    ]);
    DockPrimitive::Split(props)
}

#[component]
pub fn DockPane(mut props: DockPrimitive::PaneProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(section {
            class: Styles::dx_dock_pane
        }),
        props.attributes,
    ]);
    DockPrimitive::Pane(props)
}

#[component]
pub fn DockHeader(mut props: DockPrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_dock_header
        }),
        props.attributes,
    ]);
    DockPrimitive::Header(props)
}

#[component]
pub fn DockTabList(mut props: DockPrimitive::TabListProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_dock_tab_list
        }),
        props.attributes,
    ]);
    DockPrimitive::TabList(props)
}

#[component]
pub fn DockTab(mut props: DockPrimitive::TabProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_dock_tab
        }),
        props.attributes,
    ]);
    DockPrimitive::Tab(props)
}

#[component]
pub fn DockCloseButton(mut props: DockPrimitive::CloseButtonProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_dock_close
        }),
        props.attributes,
    ]);
    DockPrimitive::CloseButton(props)
}

#[component]
pub fn DockZoomButton(mut props: DockPrimitive::ZoomButtonProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_dock_zoom
        }),
        props.attributes,
    ]);
    DockPrimitive::ZoomButton(props)
}

#[component]
pub fn DockPanel(mut props: DockPrimitive::PanelProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_dock_panel
        }),
        props.attributes,
    ]);
    DockPrimitive::Panel(props)
}
