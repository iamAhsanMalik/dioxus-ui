use dioxus::prelude::*;
use dioxus_components::progress::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%; max-width: 30rem;",
            div { style: "display: flex; flex-direction: column; gap: 0.7rem;",
                Progress { value: 78.0, buffered: 92.0, tone: ProgressTone::Success, size: ProgressSize::Md, show_value: true, aria_label: "Upload progress" }
                Progress { value: 54.0, tone: ProgressTone::Warning, size: ProgressSize::Md, striped: true, animated: true, show_value: true, aria_label: "Build progress" }
                Progress { value: 32.0, tone: ProgressTone::Error, size: ProgressSize::Sm, show_value: true, aria_label: "Storage quota" }
                Progress { value: None, tone: ProgressTone::Info, size: ProgressSize::Lg, aria_label: "Syncing workspace" }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1.25rem;",
                CircularProgress { value: 86.0, tone: ProgressTone::Success, size: 56 }
                CircularProgress { value: 62.0, tone: ProgressTone::Info, size: 56 }
                CircularProgress { value: 38.0, tone: ProgressTone::Warning, size: 56 }
                CircularProgress { value: 18.0, tone: ProgressTone::Error, size: 56 }
            }
        }
    }
}
