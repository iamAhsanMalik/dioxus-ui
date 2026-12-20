#![doc = include_str!("../README.md")]

use dioxus::prelude::*;

mod components;
pub use components::*;
mod compound;
pub use compound::*;

/// The shared theme stylesheet every component's styles build on.
///
/// Include it once at the root of your app:
///
/// ```rust, ignore
/// document::Stylesheet { href: dioxus_components::THEME }
/// ```
pub const THEME: Asset = asset!("/assets/dx-components-theme.css");

/// Creates a synthetic [`MouseEvent`] for keyboard activation (Enter/Space) on
/// interactive non-`<button>` elements (`role="button"`), ensuring pointer and
/// keyboard users trigger the exact same `onclick` handler across all platforms.
pub(crate) fn synthetic_mouse_event() -> dioxus::prelude::MouseEvent {
    use dioxus::html::{
        geometry::{ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint},
        input_data::{MouseButton, MouseButtonSet},
        HasMouseData, InteractionLocation, ModifiersInteraction, MouseData, PointerInteraction,
    };

    struct KeyboardClickData;

    impl HasMouseData for KeyboardClickData {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    impl InteractionLocation for KeyboardClickData {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::zero()
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::zero()
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::zero()
        }
    }

    impl dioxus::html::InteractionElementOffset for KeyboardClickData {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::zero()
        }
        fn coordinates(&self) -> Coordinates {
            Coordinates::new(
                ScreenPoint::zero(),
                ClientPoint::zero(),
                ElementPoint::zero(),
                PagePoint::zero(),
            )
        }
    }

    impl ModifiersInteraction for KeyboardClickData {
        fn modifiers(&self) -> dioxus::prelude::Modifiers {
            dioxus::prelude::Modifiers::empty()
        }
    }

    impl PointerInteraction for KeyboardClickData {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::Primary)
        }
        fn held_buttons(&self) -> MouseButtonSet {
            MouseButtonSet::empty()
        }
    }

    dioxus::prelude::MouseEvent::new(std::rc::Rc::new(MouseData::new(KeyboardClickData)), true)
}


#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;

    use crate::data_grid::{Aggregate, DataGrid, GridColumn};

    #[derive(Clone, PartialEq)]
    struct DemoRow {
        id: u32,
        name: String,
        qty: i64,
    }

    #[test]
    fn styled_data_grid_renders_virtualized_and_totals_via_ssr() {
        #[component]
        fn App() -> Element {
            let rows: Rc<[DemoRow]> = vec![
                DemoRow {
                    id: 1,
                    name: "Widget".into(),
                    qty: 42,
                },
                DemoRow {
                    id: 2,
                    name: "Gadget".into(),
                    qty: 8,
                },
            ]
            .into();
            let columns = vec![
                GridColumn::new("name", "Name", |r: &DemoRow| rsx! { "{r.name}" })
                    .sortable(|r| r.name.clone())
                    .editable(|r| r.name.clone()),
                GridColumn::new("qty", "Qty", |r: &DemoRow| rsx! { "{r.qty}" })
                    .sortable_num(|r| r.qty as f64)
                    .aggregate(Aggregate::Sum),
            ];
            rsx! {
                DataGrid::<DemoRow> {
                    rows,
                    columns,
                    row_id: |r: &DemoRow| r.id.to_string(),
                    selectable: true,
                    virtualize: true,
                    export_csv_filename: Some("inventory.csv"),
                    search_text: Some((|r: &DemoRow| r.name.clone()) as fn(&DemoRow) -> String),
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="grid""#));
        assert!(html.contains(r#"aria-multiselectable="true""#));
        assert!(html.contains("Widget"));
        assert!(html.contains("50"));
        assert!(html.contains("Export CSV"));
    }

    #[test]
    fn batch2_all_13_styled_components_render_via_ssr() {
        use crate::{
            alert::{Alert, AlertDescription, AlertTitle, AlertVariant},
            breadcrumb::{
                Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
                BreadcrumbSeparator,
            },
            command::{
                Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
            },
            drawer::{
                Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDescription,
                DrawerHandle, DrawerTitle, DrawerTrigger,
            },
            field::{Field, FieldControl, FieldDescription, FieldError, FieldLabel},
            fieldset::{Fieldset, FieldsetLegend},
            kbd::{Kbd, KbdGroup},
            meter::{Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue},
            number_field::{
                NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement,
                NumberFieldInput,
            },
            otp_input::{OtpInput, OtpInputGroup, OtpInputSeparator, OtpInputSlot},
            resizable::{ResizableGroup, ResizableHandle, ResizablePanel},
            spinner::{Spinner, SpinnerSize},
            tree_view::{
                TreeView, TreeViewContent, TreeViewIndicator, TreeViewItem, TreeViewTrigger,
            },
        };

        #[component]
        fn App() -> Element {
            rsx! {
                Alert {
                    variant: AlertVariant::Success,
                    AlertTitle { "Saved" }
                    AlertDescription { "All changes persisted." }
                }
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem { BreadcrumbLink { href: "/", "Home" } }
                        BreadcrumbSeparator {}
                        BreadcrumbItem { BreadcrumbPage { "Components" } }
                    }
                }
                Command {
                    CommandInput { placeholder: "Type a command..." }
                    CommandList {
                        CommandEmpty { "No results" }
                        CommandGroup {
                            CommandItem { value: "open".to_string(), "Open file" }
                        }
                    }
                }
                Drawer {
                    default_open: true,
                    DrawerTrigger { "Open" }
                    DrawerBackdrop {}
                    DrawerContent {
                        DrawerHandle {}
                        DrawerTitle { "Settings" }
                        DrawerDescription { "Manage preferences" }
                        DrawerClose { "Close" }
                    }
                }
                Fieldset {
                    FieldsetLegend { "Account" }
                    Field {
                        FieldLabel { "Email" }
                        FieldControl { placeholder: "you@example.com" }
                        FieldDescription { "Used for alerts" }
                        FieldError { "Invalid email" }
                    }
                }
                KbdGroup {
                    Kbd { "⌘" }
                    Kbd { "K" }
                }
                Meter {
                    value: 65.0,
                    MeterLabel { "Storage" }
                    MeterValue {}
                    MeterTrack { MeterIndicator {} }
                }
                NumberField {
                    default_value: Some(10.0),
                    NumberFieldGroup {
                        NumberFieldDecrement { "-" }
                        NumberFieldInput {}
                        NumberFieldIncrement { "+" }
                    }
                }
                OtpInput {
                    length: 4,
                    OtpInputGroup {
                        OtpInputSlot { index: 0 }
                        OtpInputSlot { index: 1 }
                    }
                    OtpInputSeparator {}
                    OtpInputGroup {
                        OtpInputSlot { index: 2 }
                        OtpInputSlot { index: 3 }
                    }
                }
                ResizableGroup {
                    ResizablePanel { index: 0, "Left" }
                    ResizableHandle { index: 0 }
                    ResizablePanel { index: 1, "Right" }
                }
                Spinner { size: SpinnerSize::Lg, label: "Syncing" }
                TreeView {
                    default_expanded: vec!["a".to_string()],
                    TreeViewItem {
                        value: "a".to_string(),
                        TreeViewTrigger {
                            TreeViewIndicator {}
                            "Folder A"
                        }
                        TreeViewContent {
                            TreeViewItem {
                                value: "a/b".to_string(),
                                TreeViewTrigger { "File B" }
                            }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("All changes persisted."));
        assert!(html.contains("Components"));
        assert!(html.contains("Open file"));
        assert!(html.contains("Manage preferences"));
        assert!(html.contains("Account"));
        assert!(html.contains("<kbd"));
        assert!(html.contains("Storage"));
        assert!(html.contains(r#"autocomplete="one-time-code""#));
        assert!(html.contains("Syncing"));
        assert!(html.contains("File B"));
    }

    #[test]
    fn batch3_all_8_styled_components_render_via_ssr() {
        use crate::{
            carousel::{
                Carousel, CarouselIndicator, CarouselIndicators, CarouselNext, CarouselPrevious,
                CarouselSlide, CarouselTrack, CarouselViewport,
            },
            description_list::{
                DescriptionDetails, DescriptionItem, DescriptionList, DescriptionTerm,
            },
            image::{Image, ImageFallback, ImageImg, ImageLoading},
            rating::{Rating, RatingItem},
            status_bar::{
                StatusBar, StatusBarItem, StatusBarSection, StatusBarSeparator, StatusSectionAlign,
            },
            stepper::{
                Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator,
                StepperTitle, StepperTrigger,
            },
            theme::{ThemeMode, ThemeProvider, ThemeToggle},
            time_field::{
                TimeField, TimeFieldPeriod, TimeFieldSegment, TimeFieldSeparator, TimeSegmentKind,
            },
        };

        #[component]
        fn App() -> Element {
            rsx! {
                ThemeProvider {
                    default_mode: ThemeMode::Light,
                    ThemeToggle { "Light/Dark" }
                    Rating {
                        default_value: 3.0,
                        RatingItem { value: 1.0 }
                        RatingItem { value: 2.0 }
                        RatingItem { value: 3.0 }
                    }
                    Stepper {
                        default_step: 1,
                        StepperItem {
                            index: 0,
                            StepperTrigger {
                                StepperIndicator {}
                                StepperTitle { "Plan" }
                                StepperDescription { "Choose tier" }
                            }
                        }
                        StepperSeparator {}
                        StepperItem {
                            index: 1,
                            StepperTrigger {
                                StepperIndicator {}
                                StepperTitle { "Pay" }
                            }
                        }
                    }
                    TimeField {
                        TimeFieldSegment { kind: TimeSegmentKind::Hour }
                        TimeFieldSeparator {}
                        TimeFieldSegment { kind: TimeSegmentKind::Minute }
                        TimeFieldPeriod {}
                    }
                    Carousel {
                        count: 2usize,
                        CarouselViewport {
                            CarouselTrack {
                                CarouselSlide { index: 0, "Slide A" }
                                CarouselSlide { index: 1, "Slide B" }
                            }
                        }
                        CarouselPrevious {}
                        CarouselNext {}
                        CarouselIndicators {
                            CarouselIndicator { index: 0 }
                            CarouselIndicator { index: 1 }
                        }
                    }
                    DescriptionList {
                        columns: 2,
                        bordered: true,
                        DescriptionItem {
                            DescriptionTerm { "Version" }
                            DescriptionDetails { "0.8.0" }
                        }
                    }
                    Image {
                        ImageImg { src: "/banner.png", alt: "Banner" }
                        ImageLoading { "Loading..." }
                        ImageFallback { "Fallback" }
                    }
                    StatusBar {
                        StatusBarSection {
                            align: StatusSectionAlign::Start,
                            StatusBarItem { "Branch: main" }
                        }
                        StatusBarSeparator {}
                        StatusBarSection {
                            align: StatusSectionAlign::End,
                            StatusBarItem { "Ln 1, Col 1" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-theme="light""#));
        assert!(html.contains("Choose tier"));
        assert!(html.contains("Slide A"));
        assert!(html.contains("0.8.0"));
        assert!(html.contains("Branch: main"));
        assert!(html.contains("Ln 1, Col 1"));
    }

    #[test]
    fn batch4_all_6_styled_components_render_via_ssr() {
        use crate::{
            attachment::{
                AttachmentItem, AttachmentList, AttachmentMeta, AttachmentName, AttachmentPreview,
                AttachmentProgress, AttachmentRemove, AttachmentStatus,
            },
            bubble::{
                Bubble, BubbleAvatar, BubbleContent, BubbleFooter, BubbleHeader, BubblePlacement,
                BubbleTyping,
            },
            marker::{Marker, MarkerBadge, MarkerIcon, MarkerLabel, MarkerVariant},
            message::{
                Message, MessageAction, MessageActions, MessageAuthor, MessageContent,
                MessageHeader, MessageRole, MessageStatus, MessageTimestamp,
            },
            message_scroller::{
                MessageScroller, MessageScrollerJumpToBottom, MessageScrollerList,
                MessageScrollerViewport,
            },
            questionnaire::{
                Questionnaire, QuestionnaireDescription, QuestionnaireHeader,
                QuestionnaireNavigation, QuestionnaireNext, QuestionnaireOption, QuestionnairePrev,
                QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireStep,
                QuestionnaireSubmit, QuestionnaireTitle,
            },
        };

        #[component]
        fn App() -> Element {
            rsx! {
                MessageScroller {
                    item_count: 1usize,
                    unread_count: 2usize,
                    MessageScrollerViewport {
                        MessageScrollerList {
                            Message {
                                role: MessageRole::Assistant,
                                status: MessageStatus::Sent,
                                MessageHeader {
                                    MessageAuthor { "Assistant" }
                                    MessageTimestamp { "Now" }
                                }
                                MessageContent {
                                    Bubble {
                                        placement: BubblePlacement::Start,
                                        BubbleAvatar { "AI" }
                                        BubbleHeader { "Model" }
                                        BubbleContent {
                                            "Answer "
                                            Marker {
                                                variant: MarkerVariant::Citation,
                                                index: Some(1),
                                                interactive: true,
                                                MarkerIcon { "#" }
                                                MarkerBadge { "1" }
                                                MarkerLabel { "Source" }
                                            }
                                        }
                                        BubbleFooter { "42 tokens" }
                                        BubbleTyping {}
                                    }
                                    AttachmentList {
                                        AttachmentItem {
                                            status: AttachmentStatus::Ready,
                                            AttachmentPreview { "PDF" }
                                            AttachmentName { "design.pdf" }
                                            AttachmentMeta { "2.1 MB" }
                                            AttachmentProgress { value: 100.0 }
                                            AttachmentRemove {}
                                        }
                                    }
                                }
                                MessageActions {
                                    MessageAction { "Copy" }
                                }
                            }
                        }
                    }
                    MessageScrollerJumpToBottom {}
                }
                Questionnaire {
                    total_steps: 2usize,
                    QuestionnaireHeader {
                        QuestionnaireTitle { "Quick Poll" }
                        QuestionnaireDescription { "Pick your stack" }
                        QuestionnaireProgress {}
                    }
                    QuestionnaireStep {
                        index: 0,
                        question_id: "stack".to_string(),
                        QuestionnaireQuestion { "Primary language?" }
                        QuestionnaireOption { value: "rust".to_string(), "Rust" }
                    }
                    QuestionnaireNavigation {
                        QuestionnairePrev {}
                        QuestionnaireNext {}
                        QuestionnaireSubmit {}
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("2 new messages"));
        assert!(html.contains("42 tokens"));
        assert!(html.contains("design.pdf"));
        assert!(html.contains("Quick Poll"));
        assert!(html.contains("Step 1 of 2"));
    }

    #[test]
    fn batch5_all_5_styled_components_render_via_ssr() {
        use crate::{
            chart::{
                Chart, ChartCanvas, ChartHeader, ChartKind, ChartLegend, ChartPoint, ChartSeries,
                ChartTitle, ChartTooltip,
            },
            diff::{Diff, DiffBody, DiffHeader, DiffModeToggle, DiffStats, DiffTitle},
            editor::{Editor, EditorBody, EditorGutter, EditorInput, EditorStatus, EditorToolbar},
            settings::{
                Settings, SettingsContent, SettingsGroup, SettingsItem, SettingsItemControl,
                SettingsItemDescription, SettingsItemTitle, SettingsNavItem, SettingsSearch,
                SettingsSection, SettingsSidebar,
            },
            text_view::TextView,
        };

        #[component]
        fn App() -> Element {
            let series = vec![ChartSeries::new(
                "Throughput",
                vec![ChartPoint::new("Q1", 120.0), ChartPoint::new("Q2", 240.0)],
            )];
            rsx! {
                Chart {
                    kind: ChartKind::Area,
                    series,
                    ChartHeader { ChartTitle { "Throughput" } }
                    ChartCanvas {}
                    ChartLegend {}
                    ChartTooltip {}
                }
                Diff {
                    original: "old".to_string(),
                    modified: "new".to_string(),
                    DiffHeader {
                        DiffTitle { "config.toml" }
                        DiffStats {}
                        DiffModeToggle {}
                    }
                    DiffBody {}
                }
                TextView {
                    source: "## Summary\n\nAll checks green.".to_string(),
                }
                Settings {
                    default_section: "network".to_string(),
                    SettingsSearch {}
                    SettingsSidebar {
                        SettingsNavItem { id: "network".to_string(), "Network" }
                    }
                    SettingsContent {
                        SettingsSection {
                            id: "network".to_string(),
                            SettingsGroup {
                                SettingsItem {
                                    keywords: "proxy timeout".to_string(),
                                    SettingsItemTitle { "Request Timeout" }
                                    SettingsItemDescription { "Max wait duration." }
                                    SettingsItemControl { "30s" }
                                }
                            }
                        }
                    }
                }
                Editor {
                    default_value: String::from("fn demo() {\n    true\n}"),
                    language: "rust".to_string(),
                    EditorToolbar { "demo.rs" }
                    EditorBody {
                        EditorGutter {}
                        EditorInput {}
                    }
                    EditorStatus {}
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("Throughput"));
        assert!(html.contains("config.toml"));
        assert!(html.contains("All checks green."));
        assert!(html.contains("Request Timeout"));
        assert!(html.contains("demo.rs"));
    }

    #[test]
    fn batch6_all_3_styled_components_render_via_ssr() {
        use crate::components::{
            dock::{
                Dock, DockCloseButton, DockHeader, DockOrientation, DockPane, DockPanel, DockSplit,
                DockTab, DockTabList, DockZoomButton,
            },
            grid_layout::{GridLayout, GridLayoutHandle, GridLayoutItem, GridLayoutResizeHandle},
            list::{
                List, ListContent, ListItem, ListSearch, ListSection, ListSectionFooter,
                ListSectionHeader,
            },
        };

        #[component]
        fn App() -> Element {
            rsx! {
                Dock {
                    DockSplit {
                        id: "root".to_string(),
                        orientation: DockOrientation::Horizontal,
                        DockPane {
                            id: "left".to_string(),
                            default_tab: "files".to_string(),
                            DockHeader {
                                DockTabList {
                                    DockTab { id: "files".to_string(), "Files" }
                                    DockCloseButton { tab_id: "files".to_string() }
                                }
                                DockZoomButton {}
                            }
                            DockPanel { tab_id: "files".to_string(), "Tree view" }
                        }
                    }
                }
                GridLayout {
                    columns: 12,
                    GridLayoutItem {
                        id: "latency".to_string(),
                        default_col: 1,
                        default_row: 1,
                        default_col_span: 4,
                        default_row_span: 2,
                        GridLayoutHandle { "Latency" }
                        GridLayoutResizeHandle {}
                    }
                }
                List {
                    default_value: Some("deploy".to_string()),
                    ListSearch {}
                    ListContent {
                        ListSection {
                            id: "ops".to_string(),
                            ListSectionHeader { "Operations" }
                            ListItem { value: "deploy".to_string(), "Deploy Release" }
                            ListSectionFooter { "1 action" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("Tree view"));
        assert!(html.contains("Latency"));
        assert!(html.contains("Deploy Release"));
    }

    #[test]
    fn compound_namespaces_render_styled_components_via_ssr() {
        use crate::{Accordion, Card, Resizable, Tabs};

        #[component]
        fn App() -> Element {
            rsx! {
                Accordion::Root {
                    Accordion::Item { index: 0,
                        Accordion::Trigger { "Section 1" }
                        Accordion::Content { "Accordion body" }
                    }
                }
                Resizable::Group {
                    Resizable::Panel { index: 0, "Left pane" }
                    Resizable::Handle { index: 0 }
                    Resizable::Panel { index: 1, "Right pane" }
                }
                Tabs::Root {
                    default_value: "overview".to_string(),
                    Tabs::List {
                        Tabs::Trigger { value: "overview".to_string(), index: 0usize, "Overview" }
                    }
                    Tabs::Content { value: "overview".to_string(), index: 0usize, "Tab body" }
                }
                Card::Root {
                    Card::Header {
                        Card::Title { "Compound Card" }
                    }
                    Card::Content { "Card content" }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("Section 1"));
        assert!(html.contains("Left pane"));
        assert!(html.contains("Right pane"));
        assert!(html.contains("Overview"));
        assert!(html.contains("Compound Card"));
    }

    #[test]
    fn core_implementation_bug_regressions_render_correctly_via_ssr() {
        use crate::accordion::{
            Accordion, AccordionContent, AccordionItem, AccordionTrigger, Styles as AccordionStyles,
        };
        use crate::badge::{Badge, Styles as BadgeStyles};
        use crate::button::Button;
        use crate::card::{Card, CardContent, CardHeader, CardTitle, Styles as CardStyles};
        use crate::checkbox::{Checkbox, Styles as CheckboxStyles};
        use crate::dialog::{Dialog, DialogTitle};
        use crate::input::{Input, Styles as InputStyles};
        use crate::popover::{PopoverRoot, PopoverTrigger};
        use crate::progress::{Progress, Styles as ProgressStyles};

        #[component]
        fn App() -> Element {
            let pop_id = use_signal(|| Some("pop-root-id".to_string()));
            let dlg_id = use_signal(|| Some("dlg-popup-id".to_string()));

            rsx! {
                PopoverRoot { id: pop_id,
                    PopoverTrigger { "Open Popover" }
                }
                Input { class: "custom-input", placeholder: "Email" }
                Badge { class: "custom-badge", "Beta" }
                Button { "Default Button" }
                Button { r#type: "submit", "Submit Button" }
                Accordion { class: "custom-accordion",
                    AccordionItem { index: 0, class: "custom-acc-item",
                        AccordionTrigger { class: "custom-acc-trigger", "Item 1" }
                        AccordionContent { class: "custom-acc-content", "Body 1" }
                    }
                }
                Card { class: "custom-card",
                    CardHeader { class: "custom-card-header",
                        CardTitle { "Card Heading" }
                    }
                    CardContent { "Card Body" }
                }
                Checkbox { class: "custom-checkbox" }
                Dialog { id: dlg_id, default_open: true,
                    DialogTitle { "Confirm Action" }
                }
                Progress { value: 50.0, class: "custom-progress",
                    span { "50% complete" }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });

        // Popover forwards id to root
        assert!(html.contains(r#"id="pop-root-id""#));

        // Input merges consumer class with component class
        assert!(html.contains(InputStyles::dx_input.inner));
        assert!(html.contains("custom-input"));

        // Badge omits stray padding attribute and merges classes
        assert!(!html.contains(r#"padding="true""#));
        assert!(html.contains(BadgeStyles::dx_badge.inner));
        assert!(html.contains("custom-badge"));

        // Button defaults to type="button" and preserves explicit type="submit"
        assert!(html.contains(r#"type="button""#));
        assert!(html.contains(r#"type="submit""#));

        // Accordion drops hardcoded width="15rem" and merges classes
        assert!(!html.contains("15rem"));
        assert!(html.contains(AccordionStyles::dx_accordion.inner));
        assert!(html.contains("custom-accordion"));

        // Card and Checkbox merge consumer classes
        assert!(html.contains(CardStyles::dx_card.inner));
        assert!(html.contains("custom-card"));
        assert!(html.contains(CheckboxStyles::dx_checkbox.inner));
        assert!(html.contains("custom-checkbox"));

        // Dialog binds id to the dialog popup element
        assert!(html.contains(r#"id="dlg-popup-id""#));
        assert!(html.contains("Confirm Action"));

        // Progress merges classes and renders children alongside indicator
        assert!(html.contains(ProgressStyles::dx_progress.inner));
        assert!(html.contains("custom-progress"));
        assert!(html.contains(ProgressStyles::dx_progress_indicator.inner));
        assert!(html.contains("50% complete"));
    }
}

