use pulldown_cmark::{Event, Parser};
use std::time::Instant;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

fn prose_fixture() -> String {
    let mut s = String::new();
    let mut i = 0;
    while s.len() < 144 * 1024 {
        s.push_str(&format!("Paragraph {} explains another step of the plan in some detail, with enough words to wrap across a couple of lines in the chat view.\n\n", i));
        i += 1;
    }
    s
}

fn fence_fixture() -> String {
    let mut s = String::from("Here is the code:\n\n```go\n");
    for i in 0..600 {
        s.push_str(&format!("func f{}() {{ x := compute({}, \"some string value here\"); return x*2 + helper(x) }}\n", i, i));
    }
    s.push_str("```\n");
    s
}

fn list_fixture() -> String {
    let mut s = String::new();
    for i in 0..2000 {
        s.push_str(&format!("- item {} with some **bold** text and `code` inline here\n", i));
    }
    s
}


fn segs_to_ansi(segs: &[(Style, &str)], out: &mut String) {
    for (st, text) in segs {
        let fg = st.foreground;
        out.push_str(&format!("\x1b[38;2;{};{};{}m{}\x1b[0m", fg.r, fg.g, fg.b, text));
    }
}

// Full pulldown parse -> flattened text (no wrap, no ANSI prose styling).
fn render_parse_only(md: &str) -> String {
    let mut out = String::with_capacity(md.len() * 2);
    for ev in Parser::new(md) {
        match ev {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak | Event::End(_) => out.push('\n'),
            _ => {}
        }
    }
    out
}

// Full parse + syntect-highlight every fenced line from scratch (the
// "Rust does the same quadratic algorithm" case).
fn render_fence_full(ss: &SyntaxSet, theme: &syntect::highlighting::Theme, md: &str) -> String {
    let syntax = ss.find_syntax_by_token("go").unwrap();
    let mut hl = HighlightLines::new(syntax, theme);
    let mut out = String::with_capacity(md.len() * 4);
    let mut in_fence = false;
    for line in LinesWithEndings::from(md) {
        if line.starts_with("```") { in_fence = !in_fence; continue; }
        if in_fence {
            let segs: Vec<(Style, &str)> = hl.highlight_line(line, &ss).unwrap();
            segs_to_ansi(&segs, &mut out);
        } else { out.push_str(line); }
    }
    out
}

fn bench<F: FnMut() -> String>(label: &str, reps: usize, mut f: F) {
    let mut times = Vec::new();
    let mut lens = 0;
    for _ in 0..reps {
        let t = Instant::now();
        let out = f();
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        lens = out.len();
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{:52} median {:9.2} ms  min {:9.2} ms  out {} B ({} reps)", label, times[times.len()/2], times[0], lens, reps);
}

fn wrap_text(text: &str, width: usize, out: &mut String) {
    let mut col = 0usize;
    for word in text.split_whitespace() {
        let wl = word.chars().count();
        if col > 0 && col + 1 + wl > width { out.push('\n'); col = 0; }
        if col > 0 { out.push(' '); col += 1; }
        out.push_str(word); col += wl;
    }
    out.push_str("\n\n");
}

// Fair e2e: pulldown parse -> styled (bold/code) + word-wrapped text,
// fences through syntect. Simpler theme than glamour, same feature set.
fn render_e2e(ss: &SyntaxSet, theme: &syntect::highlighting::Theme, md: &str) -> String {
    use pulldown_cmark::{CodeBlockKind, Tag, TagEnd};
    let mut out = String::with_capacity(md.len() * 3);
    let mut buf = String::new();
    let mut in_fence = false;
    let mut hl: Option<HighlightLines> = None;
    for ev in Parser::new(md) {
        match ev {
            Event::Start(Tag::CodeBlock(kind)) => {
                if matches!(kind, CodeBlockKind::Fenced(_)) {
                    let syntax = ss.find_syntax_by_token("go").unwrap();
                    hl = Some(HighlightLines::new(syntax, theme));
                    in_fence = true;
                }
            }
            Event::End(TagEnd::CodeBlock) => { in_fence = false; hl = None; }
            Event::Text(t) => {
                if in_fence {
                    if let Some(h) = hl.as_mut() {
                        let segs: Vec<(Style, &str)> = h.highlight_line(&t, ss).unwrap();
                        segs_to_ansi(&segs, &mut out);
                    } else { out.push_str(&t); }
                } else { buf.push_str(&t); }
            }
            Event::Code(t) => { buf.push_str(&format!("\x1b[36m{}\x1b[0m", t)); }
            Event::Start(Tag::Strong) => buf.push_str("\x1b[1m"),
            Event::End(TagEnd::Strong) => buf.push_str("\x1b[0m"),
            Event::Start(Tag::Item) => buf.push_str("- "),
            Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Item) => {
                if !buf.trim().is_empty() { wrap_text(&buf, 120, &mut out); buf.clear(); }
            }
            _ => {}
        }
    }
    if in_fence {
        if let Some(h) = hl.as_mut() {
            let segs: Vec<(Style, &str)> = h.highlight_line("", ss).unwrap();
            segs_to_ansi(&segs, &mut out);
        }
    }
    out
}

fn noop() -> bool { std::env::args().any(|a| a == "noop") }

fn main() {
    if noop() { println!("noop"); return; }
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    let theme = &ts.themes["base16-ocean.dark"];

    let prose = prose_fixture();
    let fence = fence_fixture();
    let list = list_fixture();
    println!("fixtures: prose {} B, fence {} B ({} lines), list {} B", prose.len(), fence.len(), fence.lines().count(), list.len());

    bench("prose 144KB pulldown parse+collect", 20, || render_parse_only(&prose));
    bench("list 2000 items pulldown parse+collect", 20, || render_parse_only(&list));
    bench("fence 40KB pulldown parse+collect (no highlight)", 20, || render_parse_only(&fence));
    bench("fence 40KB parse + syntect highlight all lines", 20, || render_fence_full(&ss, theme, &fence));

    // Growth: append one line at a time, full re-render each flush.
    let lines: Vec<&str> = fence.split_inclusive('\n').collect();
    for (label, incremental) in [("full re-render per flush", false), ("incremental per-line cache", true)] {
        let t = Instant::now();
        let mut acc = String::new();
        if incremental {
            let syntax = ss.find_syntax_by_token("go").unwrap();
            let mut hl = HighlightLines::new(syntax, theme);
            let mut in_fence = false;
            for line in &lines {
                if line.starts_with("```") { in_fence = !in_fence; acc.push_str(line); continue; }
                if in_fence {
                    let segs: Vec<(Style, &str)> = hl.highlight_line(line, &ss).unwrap();
                    segs_to_ansi(&segs, &mut acc);
                } else { acc.push_str(line); }
            }
        } else {
            for line in &lines {
                acc.push_str(line);
                std::hint::black_box(render_fence_full(&ss, theme, &acc));
            }
        }
        println!("fence growth to {} B: {:46} {:9.2} ms total (out {} B)", fence.len(), label, t.elapsed().as_secs_f64()*1000.0, acc.len());
    bench("E2E prose pulldown+wrap+style", 20, || render_e2e(&ss, theme, &prose));
    bench("E2E list pulldown+wrap+style", 20, || render_e2e(&ss, theme, &list));
    bench("E2E fence pulldown+syntect+wrap", 20, || render_e2e(&ss, theme, &fence));
    // prose growth, full e2e re-render per paragraph flush
    {
        let t = Instant::now();
        let mut acc = String::new();
        for para in prose.split_inclusive("\n\n") {
            acc.push_str(para);
            std::hint::black_box(render_e2e(&ss, theme, &acc));
        }
        println!("prose growth: {:46} {:9.2} ms total", "full e2e re-render per flush", t.elapsed().as_secs_f64()*1000.0);
    }
    }
}
