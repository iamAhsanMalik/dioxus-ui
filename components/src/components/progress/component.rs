use dioxus::prelude::*;
use dioxus_primitives::Progress;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/progress/style.css")]
pub struct Styles;

#[component]
pub fn Progress(props: Progress::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_progress,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Progress::Root {
            value: props.value,
            max: props.max,
            attributes: merged,
            Progress::Indicator { class: Styles::dx_progress_indicator }
            {props.children}
        }
    }
}
