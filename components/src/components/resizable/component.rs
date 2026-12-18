use dioxus::prelude::*;
use dioxus_primitives::Resizable as ResizablePrimitive;
pub use dioxus_primitives::Resizable::Orientation as ResizableOrientation;

#[css_module("/src/components/resizable/style.css")]
pub struct Styles;

#[component]
pub fn ResizableGroup(props: ResizablePrimitive::GroupProps) -> Element {
    rsx! {
        ResizablePrimitive::Group {
            class: Styles::dx_resizable_group,
            orientation: props.orientation,
            default_sizes: props.default_sizes,
            on_layout_change: props.on_layout_change,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ResizablePanel(props: ResizablePrimitive::PanelProps) -> Element {
    rsx! {
        ResizablePrimitive::Panel {
            class: Styles::dx_resizable_panel,
            index: props.index,
            default_size: props.default_size,
            min_size: props.min_size,
            max_size: props.max_size,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ResizableHandle(props: ResizablePrimitive::HandleProps) -> Element {
    rsx! {
        ResizablePrimitive::Handle {
            class: Styles::dx_resizable_handle,
            index: props.index,
            step: props.step,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}
