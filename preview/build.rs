use dioxus_core::prelude::*;

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let out_dir = std::path::PathBuf::from(out_dir);
    println!("cargo:rerun-if-changed=src/components");
    sync_root_skill_file();
    // Process all markdown files in each component folder.
    for folder in std::fs::read_dir("src/components").unwrap().flatten() {
        if !folder.file_type().unwrap().is_dir() {
            continue;
        }
        let folder_path = folder.path();
        walk_markdown_dir(&folder_path, &out_dir).unwrap();
    }
    // Read each component's description from the styled components library.
    let library_components = std::path::Path::new("../components/src/components");
    println!("cargo:rerun-if-changed={}", library_components.display());
    for folder in std::fs::read_dir(library_components).unwrap().flatten() {
        let component_json = folder.path().join("component.json");
        if !component_json.exists() {
            continue;
        }
        let out_folder = out_dir.join(folder.file_name());
        std::fs::create_dir_all(&out_folder).unwrap();
        let description = read_component_description(&component_json);
        std::fs::write(out_folder.join("description.txt"), description).unwrap();
    }
}

fn walk_markdown_dir(dir: &std::path::Path, out_dir: &std::path::Path) -> std::io::Result<()> {
    let folder_name = dir.file_name().unwrap();
    let folder_name = folder_name.to_string_lossy();
    let out_folder = out_dir.join(&*folder_name);
    std::fs::create_dir_all(&out_folder).unwrap();
    for file in std::fs::read_dir(dir).unwrap().flatten() {
        if file.file_type().unwrap().is_dir() {
            walk_markdown_dir(&file.path(), &out_folder)?;
            continue;
        }
        if file.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if file.path().extension() == Some(std::ffi::OsStr::new("md")) {
            let raw_markdown =
                std::fs::read_to_string(file.path()).expect("Failed to read markdown file");
            let markdown = process_markdown_to_html(&file.path(), &raw_markdown);
            let out_file_path = out_folder.join(file.file_name()).with_extension("html");
            std::fs::write(out_file_path, markdown).unwrap();
            if file.file_name() == std::ffi::OsStr::new("docs.md") {
                std::fs::write(out_folder.join("docs.md"), raw_markdown).unwrap();
            }
            continue;
        }
    }
    Ok(())
}

fn sync_root_skill_file() {
    let root_skill = std::path::Path::new("../SKILL.md");
    println!("cargo:rerun-if-changed={}", root_skill.display());
    let Ok(content) = std::fs::read(root_skill) else {
        return;
    };
    let public_skill = std::path::Path::new("public/SKILL.md");
    if let Ok(existing) = std::fs::read(public_skill) {
        if existing == content {
            return;
        }
    }
    if let Some(parent) = public_skill.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(public_skill, content);
}

fn strip_leading_h1(input: &str) -> &str {
    let trimmed = input.trim_start();
    if let Some(rest) = trimmed.strip_prefix("# ") {
        rest.split_once('\n')
            .map(|(_, after)| after.trim_start_matches(['\r', '\n']))
            .unwrap_or("")
    } else {
        input
    }
}

fn process_markdown_to_html(markdown_path: &std::path::Path, markdown_input: &str) -> String {
    println!("cargo:rerun-if-changed={}", markdown_path.display());
    use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
    let cleaned_input = strip_leading_h1(markdown_input);
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_GFM);
    let parser = Parser::new_ext(cleaned_input, options);
    let mut events = Vec::new();
    let mut code_block: Option<(CodeBlockKind<'_>, String)> = None;

    for event in parser {
        match (&mut code_block, event) {
            (None, Event::Start(Tag::CodeBlock(kind))) => {
                code_block = Some((kind, String::new()));
            }
            (Some((_, source)), Event::Text(text)) => {
                source.push_str(&text);
            }
            (Some((kind, source)), Event::End(TagEnd::CodeBlock)) => {
                events.push(Event::Html(CowStr::Boxed(
                    render_code_block_html(kind, source).into_boxed_str(),
                )));
                code_block = None;
            }
            (None, Event::Start(Tag::Table(align))) => {
                events.push(Event::Html(CowStr::Borrowed(
                    "<div class=\"dx-table-scroll\" role=\"region\" aria-label=\"Scrollable table\" tabindex=\"0\">",
                )));
                events.push(Event::Start(Tag::Table(align)));
            }
            (None, Event::End(TagEnd::Table)) => {
                events.push(Event::End(TagEnd::Table));
                events.push(Event::Html(CowStr::Borrowed("</div>")));
            }
            (None, event) => events.push(event),
            (Some((_, source)), Event::Code(text)) => {
                source.push_str(&text);
            }
            (Some((_, source)), Event::Html(html) | Event::InlineHtml(html)) => {
                source.push_str(&html);
            }
            (Some(_), _) => {}
        }
    }

    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, events.into_iter());
    add_heading_ids(&html_output)
}

fn add_heading_ids(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 128);
    let mut rest = html;
    for tag in ["<h2>", "<h3>"] {
        let close_tag = if tag == "<h2>" { "</h2>" } else { "</h3>" };
        let open_prefix = if tag == "<h2>" { "<h2" } else { "<h3" };
        let mut rebuilt = String::with_capacity(rest.len() + 64);
        let mut cursor = rest;
        while let Some(pos) = cursor.find(tag) {
            rebuilt.push_str(&cursor[..pos]);
            let after_open = &cursor[pos + tag.len()..];
            if let Some(end_pos) = after_open.find(close_tag) {
                let inner = &after_open[..end_pos];
                let slug = slugify_heading(inner);
                rebuilt.push_str(open_prefix);
                if !slug.is_empty() {
                    rebuilt.push_str(" id=\"");
                    rebuilt.push_str(&slug);
                    rebuilt.push('"');
                }
                rebuilt.push('>');
                rebuilt.push_str(inner);
                rebuilt.push_str(close_tag);
                cursor = &after_open[end_pos + close_tag.len()..];
            } else {
                rebuilt.push_str(tag);
                cursor = after_open;
            }
        }
        rebuilt.push_str(cursor);
        out = rebuilt;
        rest = &out;
    }
    out
}

fn slugify_heading(inner_html: &str) -> String {
    let mut plain = String::new();
    let mut in_tag = false;
    for ch in inner_html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => plain.push(ch),
            _ => {}
        }
    }
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_end_matches('-').to_string()
}

fn read_component_description(component_json_path: &std::path::Path) -> String {
    println!("cargo:rerun-if-changed={}", component_json_path.display());
    let input =
        std::fs::read_to_string(component_json_path).expect("Failed to read component metadata");
    let json: serde_json::Value =
        serde_json::from_str(&input).expect("Failed to parse component metadata");
    json.get("description")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("A Dioxus component.")
        .trim()
        .to_string()
}

fn render_code_block_html(kind: &pulldown_cmark::CodeBlockKind<'_>, source: &str) -> String {
    let language = match kind {
        pulldown_cmark::CodeBlockKind::Fenced(info) => {
            let slug = info.split_whitespace().next().unwrap_or_default();
            language_from_slug(slug)
        }
        pulldown_cmark::CodeBlockKind::Indented => None,
    };

    let Some(language) = language else {
        return render_plain_code_block(source);
    };

    let source = source.trim_end_matches('\n');
    let highlighted: dioxus_code::advanced::HighlightedSource =
        dioxus_code::SourceCode::new(language, source).into();

    dioxus_ssr::render_element(rsx! {
        div {
            class: "dx-preview-code-theme",
            tabindex: "0",
            dioxus_code::Code {
                src: highlighted,
                theme: dioxus_code::CodeTheme::system(
                    dioxus_code::Theme::GITHUB_LIGHT,
                    dioxus_code::Theme::GITHUB_DARK,
                ),
            }
        }
    })
}

fn render_plain_code_block(source: &str) -> String {
    let source = source.trim_end_matches('\n');

    dioxus_ssr::render_element(rsx! {
        pre {
            code { "{source}" }
        }
    })
}

fn language_from_slug(slug: &str) -> Option<dioxus_code::Language> {
    match slug {
        "" => Some(dioxus_code::Language::Rust),
        "rs" => Some(dioxus_code::Language::Rust),
        "rust" => Some(dioxus_code::Language::Rust),
        "css" => Some(dioxus_code::Language::Css),
        slug => dioxus_code::Language::from_slug(slug),
    }
}
