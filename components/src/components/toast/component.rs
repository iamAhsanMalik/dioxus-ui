use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleAlert, CircleCheck, Info, TriangleAlert};
use dioxus_primitives::Toast;
pub use dioxus_primitives::Toast::{
    use_toast, ToastAction, ToastOptions, ToastPosition, ToastProgressKind, ToastType, ToastUpdate,
    ToastVariant, Toasts,
};
use std::time::Duration;

#[css_module("/src/components/toast/style.css")]
pub struct Styles;

#[component]
fn ToastLeadingIcon(toast_type: ToastType, show_spinner: bool) -> Element {
    if show_spinner {
        return rsx! {
            span {
                class: Styles::dx_toast_spinner,
                aria_hidden: "true",
            }
        };
    }

    rsx! {
        span { class: Styles::dx_toast_icon, aria_hidden: "true",
            match toast_type {
                ToastType::Success => rsx! { CircleCheck { size: "16px" } },
                ToastType::Error => rsx! { CircleAlert { size: "16px" } },
                ToastType::Warning => rsx! { TriangleAlert { size: "16px" } },
                ToastType::Info => rsx! { Info { size: "16px" } },
                ToastType::Loading => rsx! {
                    span { class: Styles::dx_toast_spinner }
                },
            }
        }
    }
}

#[component]
fn StyledToast(props: Toast::RootProps) -> Element {
    let toast_type = props.toast_type;
    let show_spinner = props.show_spinner;
    let has_progress = props.progress.is_some()
        || matches!(
            props.progress_kind,
            ToastProgressKind::Indeterminate | ToastProgressKind::Countdown
        );
    let has_action = props.action.is_some();
    let has_secondary = props.secondary_action.is_some();

    rsx! {
        Toast::Root {
            id: props.id,
            index: props.index,
            title: props.title,
            description: props.description,
            toast_type: props.toast_type,
            variant: props.variant,
            on_close: props.on_close,
            permanent: props.permanent,
            show_spinner: props.show_spinner,
            progress: props.progress,
            progress_kind: props.progress_kind,
            show_progress_label: props.show_progress_label,
            dismissible: props.dismissible,
            action: props.action,
            secondary_action: props.secondary_action,
            duration: props.duration,
            class: Styles::dx_toast,
            attributes: props.attributes,
            ToastLeadingIcon { toast_type, show_spinner }
            ToastContent {
                ToastTitle {}
                ToastDescription {}
                if has_progress {
                    ToastProgress {}
                }
            }
            if has_action || has_secondary {
                div { class: Styles::dx_toast_actions,
                    if has_action {
                        ToastActionButton { secondary: false }
                    }
                    if has_secondary {
                        ToastActionButton { secondary: true }
                    }
                }
            }
            ToastCloseButton {}
        }
    }
}

#[component]
fn ToastContent(props: Toast::ContentProps) -> Element {
    rsx! {
        Toast::Content {
            class: Styles::dx_toast_content,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
fn ToastTitle(props: Toast::TitleProps) -> Element {
    rsx! {
        Toast::Title {
            class: Styles::dx_toast_title,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastDescription(props: Toast::DescriptionProps) -> Element {
    rsx! {
        Toast::Description {
            class: Styles::dx_toast_description,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastProgress(props: Toast::ProgressProps) -> Element {
    rsx! {
        Toast::Progress {
            class: Styles::dx_toast_progress,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastActionButton(props: Toast::ActionProps) -> Element {
    rsx! {
        Toast::Action {
            secondary: props.secondary,
            class: Styles::dx_toast_action,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastCloseButton(props: Toast::CloseProps) -> Element {
    rsx! {
        Toast::Close {
            class: Styles::dx_toast_close,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
pub fn ToastProvider(
    #[props(default = ReadSignal::new(Signal::new(Some(Duration::from_secs(5)))))]
    default_duration: ReadSignal<Option<Duration>>,
    #[props(default = ReadSignal::new(Signal::new(10)))] max_toasts: ReadSignal<usize>,
    #[props(default)] position: ReadSignal<ToastPosition>,
    #[props(default)] render_toast: Option<Callback<Toast::RootProps, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let render_toast = render_toast
        .unwrap_or_else(|| Callback::new(|p: Toast::RootProps| rsx! { StyledToast { ..p } }));

    rsx! {
        Toast::Provider {
            class: Styles::dx_toast_container,
            default_duration,
            max_toasts,
            position,
            render_toast,
            attributes,
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus_primitives::Toast::use_toast;

    #[component]
    fn TriggerToast() -> Element {
        let toast_api = use_toast();
        use_hook(move || {
            toast_api.success(
                "Saved".to_string(),
                ToastOptions::new()
                    .description("Everything synced")
                    .progress_kind(ToastProgressKind::Countdown)
                    .permanent(false),
            );
            toast_api.loading(
                "Exporting playlist".to_string(),
                ToastOptions::new()
                    .description("Encoding audio tracks...")
                    .progress(64.0)
                    .progress_kind(ToastProgressKind::Circular)
                    .show_progress_label(true)
                    .action("Cancel", Callback::new(|_| {}))
                    .secondary_action("Logs", Callback::new(|_| {})),
            );
        });

        rsx! {}
    }

    #[test]
    fn styled_toast_renders_status_spinner_progress_modes_and_actions() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                ToastProvider {
                    position: ToastPosition::TopRight,
                    TriggerToast {}
                }
            }
        });
        dom.rebuild_in_place();
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);

        assert!(html.contains(r#"data-position="top-right""#));
        assert!(html.contains("Saved"));
        assert!(html.contains(r#"data-progress-kind="countdown""#));
        assert!(html.contains(r#"data-progress-kind="circular""#));
        assert!(html.contains("64%"));
        assert!(html.contains("Cancel"));
        assert!(html.contains("Logs"));
    }
}
