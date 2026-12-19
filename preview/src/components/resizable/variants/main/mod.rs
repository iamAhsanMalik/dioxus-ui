use dioxus_components::resizable::{ResizableGroup, ResizableHandle, ResizablePanel};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 32rem; height: 12rem;",
            ResizableGroup {
                default_sizes: vec![50.0, 50.0],
                ResizablePanel { index: 0, min_size: 20.0, max_size: 80.0,
                    div { style: "padding: 1rem;", "Left Panel" }
                }
                ResizableHandle { index: 0 }
                ResizablePanel { index: 1, min_size: 20.0, max_size: 80.0,
                    div { style: "padding: 1rem;", "Right Panel" }
                }
            }
        }
    }
}
