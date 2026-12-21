use super::{ComponentDemoData, ComponentType, ComponentVariantDemoData, HighlightedCode};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ComponentCategory {
    Forms,
    Navigation,
    Overlays,
    Feedback,
    Disclosure,
    DataDisplay,
}

impl ComponentCategory {
    pub const ALL: &'static [Self] = &[
        Self::Forms,
        Self::Navigation,
        Self::Overlays,
        Self::Feedback,
        Self::Disclosure,
        Self::DataDisplay,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Forms => "Forms",
            Self::Navigation => "Navigation",
            Self::Overlays => "Overlays",
            Self::Feedback => "Feedback",
            Self::Disclosure => "Disclosure",
            Self::DataDisplay => "Data display",
        }
    }
}

pub fn category_of(name: &str) -> ComponentCategory {
    match name {
        "button" | "input" | "textarea" | "label" | "checkbox" | "switch" | "radio_group"
        | "toggle" | "toggle_group" | "select" | "combobox" | "slider" | "calendar"
        | "date_picker" | "color_picker" | "field" | "fieldset" | "form" | "number_field"
        | "otp_input" | "rating" | "search_field" | "time_field" | "questionnaire" => {
            ComponentCategory::Forms
        }
        "navbar" | "sidebar" | "tabs" | "pagination" | "menubar" | "toolbar" | "dropdown_menu"
        | "breadcrumb" | "command" | "stepper" => ComponentCategory::Navigation,
        "dialog" | "alert_dialog" | "sheet" | "popover" | "tooltip" | "hover_card" | "drawer"
        | "context_menu" => ComponentCategory::Overlays,
        "toast" | "progress" | "skeleton" | "badge" | "alert" | "meter" | "sound" | "spinner" => {
            ComponentCategory::Feedback
        }
        "accordion" | "collapsible" | "tree_view" => ComponentCategory::Disclosure,
        "avatar" | "card" | "separator" | "aspect_ratio" | "item" | "drag_and_drop_list"
        | "virtual_list" | "scroll_area" | "tag_group" | "carousel" | "data_grid"
        | "description_list" | "image" | "kbd" | "resizable" | "status_bar" | "theme"
        | "attachment" | "bubble" | "marker" | "message" | "message_scroller" | "chart"
        | "audio_player" | "diff" | "dock" | "editor" | "grid_layout" | "list" | "markdown"
        | "pdf_viewer" | "qr_code" | "settings" | "text_view" | "video_player" | "world_map" => {
            ComponentCategory::DataDisplay
        }
        _ => ComponentCategory::DataDisplay,
    }
}

macro_rules! examples {
    ($($name:ident $(($kind:ident))? $([$($variant:ident),*])?),* $(,)?) => {
        $(
            pub(crate) mod $name {
                pub(crate) use dioxus_components::$name as component;
                #[allow(unused)]
                pub use component::*;
                pub(crate) mod variants {
                    pub(crate) mod main;
                    $(
                        $(
                            pub(crate) mod $variant;
                        )*
                    )?
                }
            }
        )*
        pub(crate) static DEMOS: &[ComponentDemoData] = &[
            $(
                examples!(@demo $name $( $kind )? $([$($variant),*])?),
            )*
        ];
    };

    (@kind) => { ComponentType::Normal };
    (@kind normal) => { ComponentType::Normal };
    (@kind block) => { ComponentType::Block };

    // Normal components: no variant-level css_highlighted
    (@demo $name:ident $([$($variant:ident),*])?) => {
        ComponentDemoData {
            name: stringify!($name),
            r#type: ComponentType::Normal,
            description: include_str!(concat!(
                env!("OUT_DIR"),
                "/",
                stringify!($name),
                "/description.txt"
            )),
            docs: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.html")),
            docs_md: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.md")),
            component: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/component.rs")),
            },
            style: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/style.css")),
            },
            variants: &[
                ComponentVariantDemoData {
                    name: "main",
                    rs_highlighted: HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/main/mod.rs")),
                    },
                    css_highlighted: None,
                    component: $name::variants::main::Demo,
                },
                $(
                    $(
                        ComponentVariantDemoData {
                            name: stringify!($variant),
                            rs_highlighted: HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/", stringify!($variant), "/mod.rs")),
                            },
                            css_highlighted: None,
                            component: $name::variants::$variant::Demo,
                        },
                    )*
                )?
            ],
        }
    };

    // Block components: rendered in iframe, with shared demo.css
    (@demo $name:ident block $([$($variant:ident),*])?) => {
        ComponentDemoData {
            name: stringify!($name),
            r#type: ComponentType::Block,
            description: include_str!(concat!(
                env!("OUT_DIR"),
                "/",
                stringify!($name),
                "/description.txt"
            )),
            docs: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.html")),
            docs_md: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.md")),
            component: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/component.rs")),
            },
            style: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/style.css")),
            },
            variants: &[
                ComponentVariantDemoData {
                    name: "main",
                    rs_highlighted: HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/main/mod.rs")),
                    },
                    css_highlighted: Some(HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/demo.css")),
                    }),
                    component: $name::variants::main::Demo,
                },
                $(
                    $(
                        ComponentVariantDemoData {
                            name: stringify!($variant),
                            rs_highlighted: HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/", stringify!($variant), "/mod.rs")),
                            },
                            css_highlighted: Some(HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/demo.css")),
                            }),
                            component: $name::variants::$variant::Demo,
                        },
                    )*
                )?
            ],
        }
    };
}

examples!(
    accordion,
    alert,
    alert_dialog,
    aspect_ratio,
    attachment,
    audio_player,
    avatar,
    badge,
    breadcrumb,
    bubble,
    button[size, icon],
    calendar[simple, internationalized, range, multi_month, unavailable_dates],
    card,
    carousel,
    chart[large_dataset, sparklines_and_kpi, donut_and_pie, financial_ohlc],
    checkbox,
    collapsible,
    color_picker,
    combobox[controlled, disabled, dynamic],
    command,
    context_menu,
    data_grid[virtualized, column_controls, remote_server],
    date_picker[internationalized, range, multi_month, unavailable_dates],
    description_list,
    dialog,
    diff,
    drag_and_drop_list[removable],
    drawer,
    dropdown_menu,
    editor,
    field,
    fieldset,
    form[auth, settings, multi_step],
    hover_card,
    image,
    input,
    item[variant, size, image, group],
    kbd,
    label,
    markdown,
    marker,
    menubar,
    message,
    message_scroller,
    meter,
    navbar,
    number_field,
    otp_input,
    pagination,
    pdf_viewer,
    popover,
    progress,
    qr_code,
    questionnaire,
    radio_group,
    rating,
    resizable,
    scroll_area,
    search_field,
    select[multi],
    separator,
    settings,
    sheet,
    sidebar(block)[floating, inset],
    skeleton,
    slider[dynamic_range, range],
    sound,
    spinner,
    status_bar,
    stepper,
    switch,
    tabs,
    tag_group[multi, states],
    textarea[outline, fade, ghost],
    text_view,
    dock,
    grid_layout,
    list,
    theme,
    time_field,
    toast,
    toggle,
    toggle_group,
    toolbar,
    tooltip,
    tree_view,
    video_player,
    virtual_list[random_heights],
    world_map[choropleth],
);
