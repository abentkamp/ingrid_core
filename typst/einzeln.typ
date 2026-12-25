// One puzzle: puzzle page, then solution page.
// typst compile --root . --input nr=001 [--input clues=1] [--input solution=0] [--input dir=puzzles-en] typst/einzeln.typ puzzles/001/puzzle-001.pdf
#import "zkw.typ": *

#let nr = sys.inputs.at("nr")
// --input dir=puzzles-en for another series folder.
#let dir = "/" + sys.inputs.at("dir", default: "puzzles") + "/"
#let p = json(dir + nr + "/puzzle.json")
#let clues = if sys.inputs.at("clues", default: "0") == "1" {
  json(dir + nr + "/clues.json")
} else { none }

#show: setup
#puzzle-page(p, clues: clues)
// --input solution=0 leaves out the solution page.
#if sys.inputs.at("solution", default: "1") != "0" {
  pagebreak()
  solution-page(p)
}
