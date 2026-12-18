use dioxus::prelude::*;
pub use dioxus_primitives::GridLayout::{
    clamp_item_rect, nudge_item_rect, resize_item_rect, GridItemRect,
};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, GridLayout as GridLayoutPrimitive,
};

#[css_module("/src/components/grid_layout/style.css")]
pub struct Styles;

#[component]
pub fn GridLayout(mut props: GridLayoutPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_grid_layout
        }),
        props.attributes,
    ]);
    GridLayoutPrimitive::Root(props)
}

#[component]
pub fn GridLayoutItem(mut props: GridLayoutPrimitive::ItemProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(article {
            class: Styles::dx_grid_item
        }),
        props.attributes,
    ]);
    GridLayoutPrimitive::Item(props)
}

#[component]
pub fn GridLayoutHandle(mut props: GridLayoutPrimitive::HandleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_grid_handle
        }),
        props.attributes,
    ]);
    GridLayoutPrimitive::Handle(props)
}

#[component]
pub fn GridLayoutResizeHandle(mut props: GridLayoutPrimitive::ResizeHandleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_grid_resize_handle
        }),
        props.attributes,
    ]);
    GridLayoutPrimitive::ResizeHandle(props)
}
