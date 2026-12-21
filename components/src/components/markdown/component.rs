use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Markdown as MarkdownPrimitive,
};

pub use dioxus_primitives::Markdown::{
    extract_toc, is_safe_markdown_url, parse_inline_spans, parse_markdown_blocks, slugify_heading,
    InlineSpan, MarkdownBlock, MarkdownCalloutKind, TocItem,
};

#[css_module("/src/components/markdown/style.css")]
pub struct Styles;

/// Typography scale for [`Markdown`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl MarkdownSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Styled prose Markdown renderer with optional Table of Contents, callouts, and task lists.
#[component]
pub fn Markdown(
    content: String,
    #[props(default)] size: MarkdownSize,
    #[props(default = false)] show_toc: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(article {
        class: Styles::dx_markdown,
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        MarkdownPrimitive::Root {
            content,
            show_toc,
            attributes: merged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::audio_player::{AudioPlayer, AudioPlayerVariant};
    use crate::components::pdf_viewer::PdfViewer;
    use crate::components::video_player::{VideoPlayer, VideoPlayerVariant};
    use dioxus_primitives::AudioPlayer::AudioTrack;
    use dioxus_primitives::VideoPlayer::{VideoChapter, VideoQuality, VideoSubtitleTrack};

    #[test]
    fn batch12_media_primitives_render_all_components_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                VideoPlayer {
                    src: "https://example.com/vlc-demo.mp4".to_string(),
                    title: Some("VLC Demo Clip".to_string()),
                    default_duration: 320.0,
                    variant: VideoPlayerVariant::Default,
                    chapters: vec![VideoChapter { title: "Intro".into(), start_secs: 0.0, end_secs: Some(45.0) }],
                    qualities: vec![VideoQuality { label: "1080p".into(), src: "https://example.com/vlc-demo.mp4".into() }],
                    subtitles: vec![VideoSubtitleTrack { src: "/en.vtt".into(), label: "English".into(), srclang: "en".into(), default: true }],
                }
                AudioPlayer {
                    variant: AudioPlayerVariant::Full,
                    tracks: vec![
                        AudioTrack {
                            id: "1".into(),
                            title: "Dioxus Lo-Fi".into(),
                            artist: "Selfima".into(),
                            album: None,
                            src: "https://example.com/t1.mp3".into(),
                            cover: None,
                            duration_secs: 185.0,
                        },
                        AudioTrack {
                            id: "2".into(),
                            title: "Edge Beats".into(),
                            artist: "Selfima".into(),
                            album: None,
                            src: "https://example.com/t2.mp3".into(),
                            cover: None,
                            duration_secs: 210.0,
                        },
                    ],
                }
                PdfViewer {
                    src: "https://example.com/manual.pdf".to_string(),
                    title: "VLC Guide.pdf".to_string(),
                    total_pages: 8,
                }
                Markdown {
                    content: "# Release Notes\n\n> [!NOTE]\n> Media primitives ready.\n\n- [x] VideoPlayer\n- [x] AudioPlayer\n".to_string(),
                    show_toc: true,
                    size: MarkdownSize::Md,
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("VLC Demo Clip"));
        assert!(html.contains("1080p"));
        assert!(html.contains("Dioxus Lo-Fi"));
        assert!(html.contains("VLC Guide.pdf"));
        assert!(html.contains("Release Notes"));
        assert!(html.contains(r#"data-callout="note""#));
    }
}
