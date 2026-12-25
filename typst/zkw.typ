// Layout for the Zuordnungs-Kreuzwort series. Puzzle data comes from zkw's puzzle.json, clues
// from clues.json (same order as puzzle.json). See PLAN.md, section 4.

// Printed labels per puzzle language (puzzle.json "lang"; German if missing).
#let labels = (
  de: (
    no: "Nr.",
    across: "Waagerecht",
    down: "Senkrecht",
    solution: "Lösung",
    intro: [Finden Sie die Lösungswörter zu den Hinweisen und finden Sie die passende Stelle im
      Gitter, um diese einzutragen.],
  ),
  en: (
    no: "No.",
    across: "Across",
    down: "Down",
    solution: "Solution",
    intro: [Solve the clues and find the right place in the grid for each answer.],
  ),
)
#let lang-of(p) = p.at("lang", default: "de")
#let label(p, key) = labels.at(lang-of(p)).at(key)

#let text-font = "Libertinus Serif"
#let grid-font = "DejaVu Sans Mono"

#let setup(body) = {
  set document(title: "Zuordnungs-Kreuzwort")
  set page(paper: "a4", margin: (x: 15mm, top: 15mm, bottom: 15mm))
  set text(font: text-font, lang: "de", size: 10pt)
  set par(justify: false)
  body
}

// Puzzle number as printed: 1, not 001.
#let nr-text(p) = str(p.number)

// The grid. With `solution: true` every letter is printed; otherwise only the revealed cells.
#let puzzle-grid(p, cell: 10mm, solution: false) = {
  let revealed = (:)
  for rc in p.revealed {
    revealed.insert(str(rc.at(0) - 1) + "," + str(rc.at(1) - 1), true)
  }
  let cells = ()
  for r in range(p.height) {
    let row = p.solution.at(r).clusters()
    for c in range(p.width) {
      let ch = row.at(c)
      if ch == "#" {
        cells.push(grid.cell(fill: black)[])
      } else if solution or revealed.at(str(r) + "," + str(c), default: false) {
        cells.push(text(font: grid-font, weight: "bold", size: cell * 0.55, ch))
      } else {
        cells.push([])
      }
    }
  }
  grid(
    columns: (cell,) * p.width,
    rows: (cell,) * p.height,
    stroke: 0.6pt + black,
    align: center + horizon,
    ..cells,
  )
}

// Clue texts for one direction: from clues.json if given, otherwise placeholders of realistic
// length (for layout review only; placeholders never contain the answer).
#let clue-texts(p, clues, dir) = {
  let entries = p.at(dir)
  if clues == none {
    entries.enumerate().map(((i, e)) => lorem(3 + calc.rem(i * 7, 4)))
  } else {
    let given = clues.at(dir)
    let expected = entries.map(e => e.word)
    let got = given.map(c => c.word)
    assert(
      got == expected,
      message: "clues.json does not match puzzle.json (" + dir + "): " + repr(got) + " vs " + repr(expected),
    )
    given.map(c => c.clue)
  }
}

// Index of the hint word's clue in one direction's list, or none. Matched by position, so a word
// that happens to occur in both directions can't be confused.
#let hint-index(p, dir) = {
  let h = p.hint_word
  if h.dir != dir { return none }
  let entries = p.at(dir)
  for (i, e) in entries.enumerate() {
    if e.row == h.row and e.col == h.col { return i }
  }
  panic("hint word not found in the " + dir + " list")
}

// One direction's clues as a single column under its heading. The hint word's clue is struck
// through, as if a solver had already filled it in.
// One direction's clues under its heading. `sub: 2` splits them into two narrow sub-columns
// (used for large grids, so everything fits on one page).
#let clue-list(title, texts, struck: none, sub: 1, gap: 1.6mm) = {
  block(below: 2.5mm, text(weight: "bold", size: 11pt, title))
  set par(leading: 0.45em)
  let item(i, t) = block(
    above: 0pt,
    below: gap,
    breakable: false,
    // Dash in its own column, so wrapped lines align with the text.
    grid(
      columns: (auto, 1fr),
      column-gutter: 0.3em,
      if i == struck { strike(stroke: 0.8pt)[–] } else [–],
      if i == struck { strike(stroke: 0.8pt, t) } else { t },
    ),
  )
  let items = texts.enumerate().map(((i, t)) => item(i, t))
  if sub == 1 {
    items.join()
  } else {
    let half = calc.ceil(items.len() / 2)
    grid(
      columns: (1fr, 1fr),
      column-gutter: 4mm,
      items.slice(0, half).join(), items.slice(half).join(),
    )
  }
}

// Cell size for a grid: 10 mm for the classic 17 columns, smaller for wider grids, so the grid
// always fits the 170 mm text width.
#let auto-cell(p, max: 10mm) = calc.min(max, 170mm / p.width)

#let clue-columns(p, clues, sub: 1, gap: 1.6mm) = grid(
  // Waagerecht on the left, Senkrecht on the right.
  columns: (1fr, 1fr),
  column-gutter: 8mm,
  clue-list(label(p, "across"), clue-texts(p, clues, "across"), struck: hint-index(p, "across"), sub: sub, gap: gap),
  clue-list(label(p, "down"), clue-texts(p, clues, "down"), struck: hint-index(p, "down"), sub: sub, gap: gap),
)

#let puzzle-page(p, clues: none, cell: auto) = {
  // Large grids (e.g. 16 × 16): smaller cells and four narrow clue columns at 9 pt, so grid
  // and clues share one page.
  let large = p.height > 10
  let cell = if cell != auto { cell } else if large { calc.min(9.5mm, 170mm / p.width) } else { auto-cell(p) }
  set text(lang: lang-of(p))
  align(center, text(size: 18pt, weight: "bold", [#p.series #label(p, "no") #nr-text(p)]))
  v(1mm)
  align(center, text(size: 9.5pt, style: "italic", [
    #label(p, "intro")
  ]))
  v(if large { 3mm } else { 4mm })
  align(center, puzzle-grid(p, cell: cell))
  if large {
    v(5mm)
    set text(size: 9pt)
    clue-columns(p, clues, sub: 2, gap: 1.1mm)
  } else {
    v(7mm)
    clue-columns(p, clues)
  }
}

#let solution-block(p, cell: auto) = {
  let cell = if cell == auto { auto-cell(p) } else { cell }
  block(breakable: false, {
    align(center, text(size: 13pt, weight: "bold", [#label(p, "solution") #label(p, "no") #nr-text(p)]))
    v(2mm)
    align(center, puzzle-grid(p, cell: cell, solution: true))
  })
}

#let solution-page(p, cell: auto) = solution-block(p, cell: cell)
