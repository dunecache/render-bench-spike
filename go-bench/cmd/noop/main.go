package main

import (
	"fmt"

	"charm.land/glamour/v2"
	"github.com/alecthomas/chroma/v2/lexers"
	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/text"
)

// Footprint probe: links the same renderer stack a real binary would
// carry, then exits. Measures init cost + binary size, nothing else.
var _, _ = glamour.NewTermRenderer, lexers.Get

func main() {
	md := goldmark.New()
	doc := md.Parser().Parse(text.NewReader([]byte("# hi\n")))
	fmt.Println("noop", doc != nil)
}
