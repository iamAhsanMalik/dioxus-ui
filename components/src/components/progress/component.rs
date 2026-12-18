use dioxus::prelude::*;
use dioxus_primitives::Progress;

#[css_module("/src/components/progress/style.css")]
pub struct Styles;

#[component]
pub fn Progress(props: Progress::RootProps) -> Element {
    rsx! {
        Progress::Root {
            class: Styles::dx_progress,
            value: props.value,
            max: props.max,
            attributes: props.attributes,
            Progress::Indicator { class: Styles::dx_progress_indicator }
        }
    }
}
