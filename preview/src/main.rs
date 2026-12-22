use crate::layout::{AppLayout, NavigationLayout};
use crate::pages::{
    Catalog, ComponentBlockDemo, ComponentDemo, Demos, Docs, EmailClientDashboard, Home, Skill,
};
use dioxus::prelude::*;
use dioxus_code::advanced::HighlightedSource;
use dioxus_i18n::prelude::{use_init_i18n, I18nConfig};
use unic_langid::langid;

mod components;
mod dashboard;
mod icons;
mod layout;
mod pages;
mod shell;
mod showcase;
mod theme;

#[derive(Copy, Clone, PartialEq)]
pub(crate) enum ComponentType {
    /// Normal component as default.
    Normal,
    /// Component that render the preview inside an iframe for isolation.
    Block,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ComponentDemoData {
    pub(crate) name: &'static str,
    pub(crate) r#type: ComponentType,
    pub(crate) description: &'static str,
    pub(crate) docs: &'static str,
    pub(crate) docs_md: &'static str,
    pub(crate) component: HighlightedCode,
    pub(crate) style: HighlightedCode,
    pub(crate) variants: &'static [ComponentVariantDemoData],
}

#[allow(unpredictable_function_pointer_comparisons)]
#[derive(Clone, PartialEq)]
pub(crate) struct ComponentVariantDemoData {
    pub(crate) name: &'static str,
    pub(crate) rs_highlighted: HighlightedCode,
    pub(crate) css_highlighted: Option<HighlightedCode>,
    pub(crate) component: fn() -> Element,
}

#[derive(Clone, PartialEq)]
pub struct HighlightedCode {
    pub source: HighlightedSource,
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
fn main() {
    use dioxus::server::axum::{routing::post, Json, Router};
    use dioxus::server::{DioxusRouterExt, IncrementalRendererConfig, ServeConfig};

    dioxus::server::serve(|| async {
        let cfg = ServeConfig::builder()
            .incremental(
                IncrementalRendererConfig::new()
                    .static_dir(
                        std::env::current_exe()
                            .unwrap()
                            .parent()
                            .unwrap()
                            .join("public"),
                    )
                    .clear_cache(false),
            )
            .enable_out_of_order_streaming();

        let router = Router::new()
            .route(
                "/api/static_routes",
                post(|| async {
                    Json(
                        Route::static_routes()
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<String>>(),
                    )
                }),
            )
            .serve_dioxus_application(cfg, App);

        Ok(router)
    })
}

#[component]
pub fn App() -> Element {
    use_init_i18n(|| {
        I18nConfig::new(langid!("en-US"))
            .with_locale((langid!("en-US"), include_str!("i18n/en-US.ftl")))
            .with_locale((langid!("fr-FR"), include_str!("i18n/fr-FR.ftl")))
            .with_locale((langid!("es-ES"), include_str!("i18n/es-ES.ftl")))
            .with_locale((langid!("de-DE"), include_str!("i18n/de-DE.ftl")))
    });

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        document::Link { rel: "stylesheet", href: asset!("/assets/main.css") }
        document::Link { rel: "stylesheet", href: dioxus_components::THEME }
        document::Link { rel: "stylesheet", href: asset!("/assets/linear-shell.css") }
        document::Link { rel: "stylesheet", href: asset!("/assets/docs-polish.css") }
        document::Link { rel: "stylesheet", href: asset!("/assets/language-select.css") }
        Router::<Route> {}
    }
}

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[layout(AppLayout)]
    #[layout(NavigationLayout)]
    #[route("/?:iframe&:dark_mode")]
    Home {
        iframe: Option<bool>,
        dark_mode: Option<bool>,
    },
    #[route("/docs?:dark_mode")]
    Docs { dark_mode: Option<bool> },
    #[route("/skill?:dark_mode")]
    Skill { dark_mode: Option<bool> },
    #[route("/catalog?:dark_mode")]
    Catalog { dark_mode: Option<bool> },
    #[route("/demos?:dark_mode")]
    Demos { dark_mode: Option<bool> },
    #[route("/component/?:name&:iframe&:dark_mode")]
    ComponentDemo {
        name: String,
        iframe: Option<bool>,
        dark_mode: Option<bool>,
    },
    #[end_layout]
    #[route("/component/block/?:name&:variant&:dark_mode")]
    ComponentBlockDemo {
        name: String,
        variant: Option<String>,
        dark_mode: Option<bool>,
    },
    #[route("/dashboard/email-client?:dark_mode")]
    EmailClientDashboard { dark_mode: Option<bool> },
}

impl Route {
    pub fn iframe(&self) -> Option<bool> {
        match self {
            Route::Home { iframe, .. } => *iframe,
            Route::Docs { .. } => None,
            Route::Skill { .. } => None,
            Route::Catalog { .. } => None,
            Route::Demos { .. } => None,
            Route::ComponentDemo { iframe, .. } => *iframe,
            Route::ComponentBlockDemo { .. } => None,
            Route::EmailClientDashboard { .. } => None,
        }
    }

    pub fn in_iframe() -> Option<bool> {
        let route: Self = router().current();
        route.iframe()
    }

    pub fn dark_mode(&self) -> Option<bool> {
        match self {
            Route::Home { dark_mode, .. } => *dark_mode,
            Route::Docs { dark_mode, .. } => *dark_mode,
            Route::Skill { dark_mode, .. } => *dark_mode,
            Route::Catalog { dark_mode, .. } => *dark_mode,
            Route::Demos { dark_mode, .. } => *dark_mode,
            Route::ComponentDemo { dark_mode, .. } => *dark_mode,
            Route::ComponentBlockDemo { dark_mode, .. } => *dark_mode,
            Route::EmailClientDashboard { dark_mode, .. } => *dark_mode,
        }
    }

    pub fn in_dark_mode() -> Option<bool> {
        let route: Self = router().current();
        route.dark_mode()
    }

    pub fn home() -> Self {
        let iframe = Self::in_iframe();
        let dark_mode = Self::in_dark_mode();
        Self::Home { iframe, dark_mode }
    }

    pub fn docs() -> Self {
        let dark_mode = Self::in_dark_mode();
        Self::Docs { dark_mode }
    }

    pub fn catalog() -> Self {
        let dark_mode = Self::in_dark_mode();
        Self::Catalog { dark_mode }
    }

    pub fn demos() -> Self {
        let dark_mode = Self::in_dark_mode();
        Self::Demos { dark_mode }
    }

    pub fn component(name: impl ToString) -> Self {
        let iframe = Self::in_iframe();
        let dark_mode = Self::in_dark_mode();
        Self::ComponentDemo {
            name: name.to_string(),
            iframe,
            dark_mode,
        }
    }
}
