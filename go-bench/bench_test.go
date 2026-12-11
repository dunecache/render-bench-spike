package bench

import (
	"bytes"
	"fmt"
	"strings"
	"testing"

	"charm.land/glamour/v2"
	"github.com/alecthomas/chroma/v2/formatters"
	"github.com/alecthomas/chroma/v2/lexers"
	"github.com/alecthomas/chroma/v2/styles"
	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/ast"
	"github.com/yuin/goldmark/text"
)

func prose() string {
	var sb strings.Builder
	for i := 0; sb.Len() < 144<<10; i++ {
		fmt.Fprintf(&sb, "Paragraph %d explains another step of the plan in some detail, with enough words to wrap across a couple of lines in the chat view.\n\n", i)
	}
	return sb.String()
}

func fence() string {
	var sb strings.Builder
	sb.WriteString("Here is the code:\n\n```go\n")
	for i := 0; i < 600; i++ {
		fmt.Fprintf(&sb, "func f%d() { x := compute(%d, %q); return x*2 + helper(x) }\n", i, i, "some string value here")
	}
	sb.WriteString("```\n")
	return sb.String()
}

func fenceLines() []string { return strings.SplitAfter(fence(), "\n") }

func newRenderer() *glamour.TermRenderer {
	r, err := glamour.NewTermRenderer(glamour.WithStandardStyle("dark"), glamour.WithWordWrap(120))
	if err != nil { panic(err) }
	return r
}

func BenchmarkGlamourProse144KB(b *testing.B) {
	r := newRenderer()
	src := prose()
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		out, err := r.Render(src)
		if err != nil { b.Fatal(err) }
		_ = out
	}
}

func BenchmarkGlamourFenceFull(b *testing.B) {
	r := newRenderer()
	src := fence()
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		out, err := r.Render(src)
		if err != nil { b.Fatal(err) }
		_ = out
	}
}

// Line-by-line growth: full glamour render of the accumulated doc per flush.
// This is what streamingMarkdown degenerates to inside an open fence.
func BenchmarkGlamourFenceGrowth(b *testing.B) {
	r := newRenderer()
	lines := fenceLines()
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		acc := ""
		for _, ln := range lines {
			acc += ln
			out, err := r.Render(acc)
			if err != nil { b.Fatal(err) }
			_ = out
		}
	}
}

func BenchmarkGoldmarkParseWalkProse(b *testing.B) {
	md := goldmark.New()
	src := prose()
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		doc := md.Parser().Parse(text.NewReader([]byte(src)))
		var sb strings.Builder
		_ = ast.Walk(doc, func(n ast.Node, entering bool) (ast.WalkStatus, error) {
			if entering {
				if t, ok := n.(*ast.Text); ok { sb.Write(t.Segment.Value([]byte(src))) }
			}
			return ast.WalkContinue, nil
		})
		_ = sb.String()
	}
}

func BenchmarkChromaHighlightFenceOnce(b *testing.B) {
	code := fence()
	lexer := lexers.Get("go")
	style := styles.Get("monokai")
	f := formatters.Get("terminal16m")
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		it, _ := lexer.Tokenise(nil, code)
		var buf bytes.Buffer
		_ = f.Format(&buf, style, it)
		_ = buf.String()
	}
}

func listFixture() string {
	var sb strings.Builder
	for i := 0; i < 2000; i++ {
		fmt.Fprintf(&sb, "- item %d with some **bold** text and `code` inline here\n", i)
	}
	return sb.String()
}

func BenchmarkGlamourList2000(b *testing.B) {
	r := newRenderer()
	src := listFixture()
	b.ReportAllocs()
	for b.Loop() {
		out, err := r.Render(src)
		if err != nil { b.Fatal(err) }
		_ = out
	}
}

// Paragraph-at-a-time growth with a full glamour render per flush:
// the prose analogue of the fence quadratic.
func BenchmarkGlamourProseGrowth(b *testing.B) {
	r := newRenderer()
	full := prose()
	paras := strings.SplitAfter(full, "\n\n")
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		acc := ""
		for _, p := range paras {
			acc += p
			out, err := r.Render(acc)
			if err != nil { b.Fatal(err) }
			_ = out
		}
	}
}
