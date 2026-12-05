use super::{composition, content};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{RichText, Ui};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkdownSpan {
    pub text: String,
    pub strong: bool,
    pub emphasis: bool,
    pub strike: bool,
    pub code: bool,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownBlock {
    Text {
        spans: Vec<MarkdownSpan>,
        heading: Option<usize>,
        quote: usize,
        indent: usize,
    },
    Code {
        language: String,
        text: String,
    },
    Table(Vec<Vec<String>>),
    Rule,
}

#[derive(Default)]
struct Collector {
    spans: Vec<MarkdownSpan>,
    style: MarkdownSpan,
    heading: Option<usize>,
    quote: usize,
    lists: Vec<Option<u64>>,
    prefix: String,
    code: Option<(String, String)>,
    table: Option<Vec<Vec<String>>>,
    row: Vec<String>,
    cell: String,
    blocks: Vec<MarkdownBlock>,
}

impl Collector {
    fn flush(&mut self) {
        if !self.prefix.is_empty() {
            let prefix = std::mem::take(&mut self.prefix);
            self.spans.push(MarkdownSpan {
                text: prefix,
                ..Default::default()
            });
        }
        if !self.spans.is_empty() {
            self.blocks.push(MarkdownBlock::Text {
                spans: std::mem::take(&mut self.spans),
                heading: self.heading.take(),
                quote: self.quote,
                indent: self.lists.len().saturating_sub(1),
            });
        }
    }

    fn text(&mut self, text: &str, inline_code: bool) {
        if let Some((_, value)) = self.code.as_mut() {
            value.push_str(text);
        } else if self.table.is_some() {
            self.cell.push_str(text);
        } else {
            if !self.prefix.is_empty() {
                self.spans.push(MarkdownSpan {
                    text: std::mem::take(&mut self.prefix),
                    ..Default::default()
                });
            }
            let mut span = self.style.clone();
            span.text = text.to_owned();
            span.code = inline_code;
            self.spans.push(span);
        }
    }
}

#[must_use]
pub fn parse_markdown(source: &str) -> Vec<MarkdownBlock> {
    let mut c = Collector::default();
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for event in Parser::new_ext(source, options) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                c.flush();
                c.heading = Some(level as usize);
            }
            Event::Start(Tag::BlockQuote(_)) => {
                c.flush();
                c.quote += 1;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                c.flush();
                c.quote = c.quote.saturating_sub(1);
            }
            Event::Start(Tag::List(start)) => {
                c.flush();
                c.lists.push(start);
            }
            Event::End(TagEnd::List(_)) => {
                c.flush();
                c.lists.pop();
            }
            Event::Start(Tag::Item) => {
                c.flush();
                c.prefix = if let Some(Some(number)) = c.lists.last_mut() {
                    let marker = format!("{number}. ");
                    *number = number.saturating_add(1);
                    marker
                } else {
                    "• ".to_owned()
                };
            }
            Event::End(
                TagEnd::Item | TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::HtmlBlock,
            ) => c.flush(),
            Event::Start(Tag::CodeBlock(kind)) => {
                c.flush();
                let language = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_owned()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
                c.code = Some((language, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((language, text)) = c.code.take() {
                    c.blocks.push(MarkdownBlock::Code { language, text });
                }
            }
            Event::Start(Tag::Table(_)) => {
                c.flush();
                c.table = Some(Vec::new());
            }
            Event::End(TagEnd::TableCell) => c.row.push(std::mem::take(&mut c.cell)),
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => {
                if let Some(table) = c.table.as_mut() {
                    table.push(std::mem::take(&mut c.row));
                }
            }
            Event::End(TagEnd::Table) => {
                if let Some(table) = c.table.take() {
                    c.blocks.push(MarkdownBlock::Table(table));
                }
            }
            Event::Start(Tag::Strong) => c.style.strong = true,
            Event::End(TagEnd::Strong) => c.style.strong = false,
            Event::Start(Tag::Emphasis) => c.style.emphasis = true,
            Event::End(TagEnd::Emphasis) => c.style.emphasis = false,
            Event::Start(Tag::Strikethrough) => c.style.strike = true,
            Event::End(TagEnd::Strikethrough) => c.style.strike = false,
            Event::Start(Tag::Link { dest_url, .. }) => {
                c.style.url = content::safe_external_url(&dest_url).map(str::to_owned);
            }
            Event::End(TagEnd::Link) => c.style.url = None,
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => c.text(&text, false),
            Event::Code(text) => c.text(&text, true),
            Event::SoftBreak => c.text(" ", false),
            Event::HardBreak => c.text("\n", false),
            Event::TaskListMarker(checked) => c.text(if checked { "[x] " } else { "[ ] " }, false),
            Event::Rule => {
                c.flush();
                c.blocks.push(MarkdownBlock::Rule);
            }
            _ => {}
        }
    }
    c.flush();
    c.blocks
}

#[derive(Debug, Default)]
pub struct MarkdownResponse {
    pub link_clicked: Option<String>,
    pub copy_requested: Option<String>,
}
pub fn markdown(ui: &mut Ui, blocks: &[MarkdownBlock], copy_label: &str) -> MarkdownResponse {
    let theme = Theme::from_ui(ui);
    let mut result = MarkdownResponse::default();
    for (index, block) in blocks.iter().enumerate() {
        ui.push_id(index, |ui| match block {
            MarkdownBlock::Text {
                spans,
                heading,
                quote,
                indent,
            } => {
                if let Some(level) = heading {
                    let value = spans
                        .iter()
                        .map(|span| span.text.as_str())
                        .collect::<String>();
                    let size = match level {
                        1 => text::DISPLAY,
                        2 => text::HEADING,
                        _ => text::SUBHEADING,
                    };
                    ui.label(RichText::new(value).strong().size(size).color(theme.ink));
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if *indent > 0 {
                            ui.add_space((*indent).min(8) as f32 * space::MD);
                        }
                        if *quote > 0 {
                            composition::divider(ui, true, text::BODY);
                        }
                        for span in spans {
                            if let Some(url) = span.url.as_deref() {
                                if let Some(intent) = content::link(ui, &span.text, Some(url), true)
                                {
                                    result.link_clicked = Some(intent);
                                }
                            } else {
                                let mut value = RichText::new(&span.text).size(text::BODY);
                                if span.strong {
                                    value = value.strong();
                                }
                                if span.emphasis {
                                    value = value.italics();
                                }
                                if span.strike {
                                    value = value.strikethrough();
                                }
                                if span.code {
                                    value = value.monospace();
                                }
                                if *quote > 0 {
                                    value = value.color(theme.muted);
                                }
                                ui.label(value);
                            }
                        }
                    });
                }
            }
            MarkdownBlock::Code { language, text } => {
                if let Some(raw) =
                    content::code_block(ui, text, Some(language), copy_label, true, 260.0)
                {
                    result.copy_requested = Some(raw);
                }
            }
            MarkdownBlock::Table(rows) => {
                if let Some(header) = rows.first() {
                    use super::{Table, TableColumn, TableRow};
                    let columns = header
                        .iter()
                        .enumerate()
                        .map(|(i, label)| TableColumn::new(format!("col-{i}"), label.clone()));
                    Table::new("markdown-table")
                        .columns(columns)
                        .rows(rows.iter().skip(1).cloned().map(TableRow::new))
                        .show(ui);
                }
            }
            MarkdownBlock::Rule => composition::divider(ui, false, 0.0),
        });
        ui.add_space(space::XS);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parser_handles_structured_blocks_and_rejects_unsafe_links() {
        let blocks = parse_markdown(
            "# Title\n\n**bold** [bad](javascript:alert) [good](https://example.com)\n\n```rust\nlet x = 1;\n```",
        );
        assert!(matches!(
            blocks.first(),
            Some(MarkdownBlock::Text {
                heading: Some(1),
                ..
            })
        ));
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b,MarkdownBlock::Code{language,..} if language=="rust"))
        );
        assert!(
            blocks
                .iter()
                .filter_map(|b| match b {
                    MarkdownBlock::Text { spans, .. } => Some(spans),
                    _ => None,
                })
                .flatten()
                .all(|span| span
                    .url
                    .as_ref()
                    .is_none_or(|url| url.starts_with("https://")))
        );
    }
}
