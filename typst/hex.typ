// Hexagonal puzzles ("Zuordnungs-Wabenkreuzwort"): a big hexagon of hexagonal cells, words in
// three directions, thick lines (bars) between cells where a word ends.
//
// typst compile --root . --input nr=001 [--input clues=1] [--input solution=0] typst/hex.typ puzzles-hex/001/puzzle-001.pdf
//
// puzzle.json stores the grid in axial coordinates (see src/hex.rs): cell (row r, col c), 1-based,
// with q = c - 1 - R and s = r - 1 - R (R = side - 1). Pointy-top hexagons are drawn at
// x = size·√3·(q + s/2), y = 1.5·size·s. Word directions: "across" (c + 1, horizontal),
// "down" (r + 1, down to the right) and "up" (c + 1, r - 1, up to the right).
#import "zkw.typ": setup, clue-list, clue-texts, hint-index, nr-text, grid-font

#let nr = sys.inputs.at("nr")
#let dir = "/" + sys.inputs.at("dir", default: "puzzles-hex") + "/"
#let p = json(dir + nr + "/puzzle.json")
#let clues = if sys.inputs.at("clues", default: "0") == "1" {
  json(dir + nr + "/clues.json")
} else { none }

#let sqrt3 = calc.sqrt(3)

// Corner `i` of a hexagon: at 30° + 60°·i, with y pointing down (0 = lower right, 1 = bottom,
// 2 = lower left, 3 = upper left, 4 = top, 5 = upper right).
#let corner(cx, cy, size, i) = {
  let a = (30 + 60 * i) * 1deg
  (cx + size * calc.cos(a), cy + size * calc.sin(a))
}

// The edge shared with the next cell in a direction: its two corner indices.
#let bar-corners = (across: (5, 0), down: (0, 1), up: (4, 5))

#let hex-grid(p, size: 8mm, solution: false) = {
  let side = p.hex.side
  let R = side - 1
  let d = 2 * side - 1
  let width = (2 * R + 1) * sqrt3 * size
  let height = (3 * R + 2) * size
  let cell-center(r, c) = {
    let q = c - 1 - R
    let s = r - 1 - R
    (width / 2 + sqrt3 * size * (q + s / 2), height / 2 + 1.5 * size * s)
  }
  let is-cell(r, c) = {
    let (x, y) = (c - 1, r - 1)
    x + y >= R and x + y <= 3 * R
  }
  let blocks = (:)
  for b in p.hex.blocks { blocks.insert(str(b.at(0)) + "," + str(b.at(1)), true) }
  let revealed = (:)
  for rc in p.revealed { revealed.insert(str(rc.at(0)) + "," + str(rc.at(1)), true) }

  box(width: width, height: height, {
    for r in range(1, d + 1) {
      let row = p.solution.at(r - 1).clusters()
      for c in range(1, d + 1) {
        if not is-cell(r, c) { continue }
        let (cx, cy) = cell-center(r, c)
        let key = str(r) + "," + str(c)
        let block = blocks.at(key, default: false)
        place(polygon(
          fill: if block { black } else { white },
          stroke: 0.6pt + black,
          ..range(6).map(i => corner(cx, cy, size, i)),
        ))
        if not block and (solution or revealed.at(key, default: false)) {
          let w = size * 1.4
          place(dx: cx - w / 2, dy: cy - w / 2, box(width: w, height: w, align(
            center + horizon,
            text(font: grid-font, weight: "bold", size: size * 0.95, row.at(c - 1)),
          )))
        }
      }
    }
    // Bars on top of the thin cell borders.
    for b in p.hex.bars {
      let (r, c, dirname) = (b.at(0), b.at(1), b.at(2))
      let (cx, cy) = cell-center(r, c)
      let (i, j) = bar-corners.at(dirname)
      place(line(start: corner(cx, cy, size, i), end: corner(cx, cy, size, j), stroke: (
        paint: black,
        thickness: 2.6pt,
        cap: "round",
      )))
    }
  })
}

#let labels = (across: "Waagerecht", up: "Aufwärts", down: "Abwärts")

#let clue-columns(p, clues) = grid(
  columns: (1fr, 1fr, 1fr),
  column-gutter: 6mm,
  ..("across", "up", "down").map(d => clue-list(
    labels.at(d),
    clue-texts(p, clues, d),
    struck: hint-index(p, d),
    gap: 1.3mm,
  )),
)

#show: setup
#align(center, text(size: 18pt, weight: "bold", [#p.series Nr. #nr-text(p)]))
#v(1mm)
#align(center, text(size: 9.5pt, style: "italic", [
  Finden Sie die Lösungswörter zu den Hinweisen und finden Sie die passende Stelle im Gitter, um
  diese einzutragen. Dicke Linien trennen Wörter; gelesen wird waagerecht von links nach rechts,
  aufwärts und abwärts jeweils schräg nach rechts.
]))
#v(3mm)
#align(center, hex-grid(p))
#v(5mm)
#clue-columns(p, clues)

#if sys.inputs.at("solution", default: "1") != "0" {
  pagebreak()
  align(center, text(size: 13pt, weight: "bold", [Lösung Nr. #nr-text(p)]))
  v(3mm)
  align(center, hex-grid(p, size: 7mm, solution: true))
}
