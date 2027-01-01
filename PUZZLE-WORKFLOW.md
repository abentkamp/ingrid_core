# Zuordnungs-Kreuzwort: how to make puzzles

This is the working guide for producing puzzles in the series. Read it in full before generating,
checking or publishing a puzzle. Design decisions and their reasons are in `PLAN.md`; background on
the German word list is in `german-puzzle-setup.md`.

## The puzzle

- A filled 17x8 grid. All blocks are shown, and there are no clue numbers.
- Two hints are printed in the grid:
  - one random entry of 5 or more letters, written in full;
  - every occurrence of one letter, picked at random from the grid's 4 most frequent letters.
- The clues are shuffled and split into *Waagerecht* and *Senkrecht*, with no letter counts. The
  solver has to work out which clue belongs to which slot.
- The hint word gets a clue like every other entry. The PDF prints it at its (random) place in the
  list, struck through, as if someone had started solving. The template finds it by the hint word's
  position and direction in `puzzle.json`; nothing extra goes into `clues.json`.
- Umlauts are written AE/OE/UE in the grid (one letter per cell).

## Rules

**Grid patterns** (enforced by `src/pattern.rs`; `zkw` applies them automatically):
- 20–24 blocks, no two blocks sharing an edge.
- Every white cell is part of an entry of at least 2 letters; all white cells are connected.
- No entry longer than 10 letters.
- No entries of 2 or 3 letters (`--min-entry-len 4`, the default since puzzle 004). The pilot
  puzzles 001–003 still have them and were found too easy. Such grids have about 33–37 entries and
  more cells that belong to only one entry. About half of the patterns fill, versus about 80% with
  short words, so a puzzle takes roughly 2 minutes instead of 15 seconds.
- `--min-entry-len 2` restores the old rule, under which both letters of every 2-letter entry must
  belong to a crossing entry. `--two-letter-penalty` / `--three-letter-penalty` keep short entries
  as rare as possible without forbidding them.
- Soft targets: at most 2 entries of 9–10 letters, at least 28 entries (`--min-entries`), enough
  cells that belong to only one entry.

**Words** (checked by the agent, see step 2):
- Allowed: base forms (nominative singular), plurals, verb infinitives, adjective base forms,
  lexicalized participles (ANGESAGT, ABGELEGEN, GELASSEN), proper names, abbreviations, and
  ambiguous words if one reading qualifies (BOT = *der Bot*, RAN = *heran*, MIR = the space station).
- Not allowed: any other inflected form. That means conjugated verbs (SIEHT, BIN), past tense (LAG,
  GAB), subjunctive (SEI), imperative (GIB), non-lexicalized participles (GEWIDMET), *zu*-infinitives,
  comparatives and superlatives (AELTER, GROESSTE), case forms of nouns (KUEHEN, STAEDTEN), inflected
  articles and pronouns (DIE, DEM, IHN, JEDE, ANDERE), and words that only occur inside a fixed phrase or
  name (HOC, ANGELES, JEHER) or only as a verb particle (DAR, EINHER). Non-words such as AE or UE are
  rejected too.
- No taste rule: offensive but valid words (NAZI, HURE, KZ) are allowed.
- No Roman numerals (II, IV, XIV …; blocklisted). Exceptions with another meaning stay: CD, CM, MD,
  MM, MIX, XI (Greek letter). Puzzle 001 keeps its II by the user's decision.
- Contractions are allowed (AM, IM, ZUR, BEIM).
- No word may repeat across puzzles of the series. `zkw generate` and `refill` automatically leave
  out every word used in another puzzle directory (`repeats_excluded` in `puzzle.json` counts them);
  `--allow-repeats` turns this off. Puzzles 001–003 predate the rule and share a few words.
  Variants across puzzles (HAUS in one, HAEUSER in another) are allowed.
- The same word must not appear twice in one grid. Ingrid blocks exact duplicates. Variants (GEN and
  GENE, STIEL and STIELE) must be caught by hand and handled with a per-puzzle `exclude.txt` (step 2).
- `german-blocklist.txt` records every rejection with its reason. Use it as precedent for new
  judgment calls and stay consistent with it.

## Setup

```bash
cargo build --release
scripts/setup.sh        # installs the pinned Typst version into .tools/
```

The word list `wordlist.txt` (`WORD;SCORE`) is committed. `zkw` uses words with score ≥ 50, and for
2- and 3-letter words, which are scarce, score ≥ 40 (`--short-min-score`, `--short-len`).
`german-extra-words.txt` is merged in (higher score wins): all chemical elements, as two-letter
symbols (FE, AU …) and German names (EISEN, MOLYBDAEN, plus variants like KALZIUM). Add further
vetted words there rather than editing `wordlist.txt`.

## Files

```
wordlist.txt               scored word list (source data, do not edit)
german-extra-words.txt     extra scored words merged into it (chemical elements)
german-blocklist.txt       rejected words, one per line, "# reason" comments
german-approved.txt        words already checked and accepted (cache, sorted)
puzzles/index.json         list of puzzles for the collection (rebuilt by zkw)
puzzles/NNN/grid.txt       block pattern
puzzles/NNN/puzzle.json    solution, hints, shuffled across/down lists, seeds, settings
puzzles/NNN/exclude.txt    optional: words excluded for this puzzle only (variant pairs)
puzzles/NNN/clue-drafts.txt  three draft clues per word: "WORD | clue1 | clue2 | clue3"
puzzles/NNN/clues.json     final clues, same order as puzzle.json
puzzles/NNN/puzzle-NNN.pdf puzzle page + solution page
sammlung.pdf               all puzzles, then all solutions
typst/                     PDF templates
```

## Step by step

### 1. Generate

```bash
./target/release/zkw generate --seed 1000 --start 4 --count 3
```

- `--start` is the first puzzle number; continue after the highest existing one.
- Use the series base seed 1000 unless told otherwise. Everything is reproducible from the seed, the
  word list and the blocklist.
- A failed pattern costs about 80 s before `zkw` moves on, so a puzzle takes between a few seconds and
  a few minutes. Run long batches in the background.
- `generate` refuses to overwrite an existing puzzle directory unless you pass `--force`.

**Square 16 × 16 grids** (since 010):

```bash
./target/release/zkw generate --seed 1000 --start N --count 1 --width 16 --height 16 \
  --min-blocks 46 --max-blocks 52 --min-entries 50 --max-entries 100
```

Measured on 10 patterns each: with 38–44 blocks (16%, as in 17 × 8) none filled; with 46–52
blocks (19%) 6 of 10 filled, median 12 s per puzzle, 60–74 words. The PDF fits grid and clues on one page:
9.5 mm cells and four narrow clue columns at 9 pt (two per direction).

### 2. Word check (loop until clean)

```bash
./target/release/zkw unchecked puzzles/004
```

This lists the puzzle's words that are in neither `german-approved.txt` nor the blocklist. For each
unchecked word, decide by the rules above. Then:

1. Append rejected words to `german-blocklist.txt`, aligned, with a short German reason, e.g.
   `GALT      # Präteritum von gelten`.
2. Append accepted words to `german-approved.txt`, then sort it: `sort -u -o german-approved.txt german-approved.txt`.
3. Also look at the puzzle's full word list for variant pairs (singular/plural or other forms of one
   word). If there is one, add one of the two to `puzzles/NNN/exclude.txt` with a comment.
4. If anything was rejected or excluded, refill:
   `./target/release/zkw refill puzzles/NNN`
   This fills the same pattern again with the updated lists. The fill changes substantially, so run
   `unchecked` again and repeat.
5. When all words pass and there are no variant pairs:
   `./target/release/zkw approve puzzles/NNN`
   This sets `words_checked: true` and refuses if any word is blocked.

Notes:
- Expect many rounds: about 8% of new words get rejected, and puzzles have needed 3 to 22 refills.
  The approved cache makes later rounds shorter.
- `refill` stops after 10 rounds and asks for a human decision. Ask the user before continuing;
  they have so far chosen to continue with `--force`.
- `refill` refuses once a puzzle is approved or has `clues.json`, unless you pass `--force`. Never
  refill a puzzle whose clues exist without the user's consent: the clues would no longer match.
- `refill --new-pattern` discards the pattern and generates a new one, e.g. after a pattern rule
  changed. `python3` can check old grids against a new rule before deciding.
- Report every rejected word and every judgment call to the user, so they can veto them.

### 3. Draft clues

For every approved puzzle, write `puzzles/NNN/clue-drafts.txt` with three German drafts per word, in
the order of `puzzle.json` (`across` first, then `down`):

```
ATOME | Kleinste Bausteine der Materie | Teilchen aus Kern und Hülle | Gegenstand der Kernphysik
```

- Vary the three: a plain definition, a paraphrase, and a cryptic or associative clue.
- At most about 40 characters, so a clue fits on one line in the PDF.
- A clue must not contain the answer or a word sharing its stem (Rentier for REN, Haut for HAEUTEN,
  Hadrian for ADRIAN). Mark abbreviations "(Abk.)" and plurals "(Mz.)" where the clue doesn't show it.
- Element symbols are clued as symbols, e.g. FE "Eisen (chem. Zeichen)".
- Avoid two words in one puzzle defining each other (ALT "Gegenteil von neu" next to NEU).

### 3b. Fully automatic mode: choosing the clues yourself

When the user asks for a puzzle without their review, skip the clue doc and choose one clue per
word yourself, in the user's style. Analysis of their choices for 001–006 (244 clues; 41 written or
edited by them):

1. **Leave out the giveaway qualifier.** "Fluss Afrikas", not "Längster Fluss Afrikas";
   "Kriegsgott", not "Römischer Kriegsgott"; "Reizleiter", not "Reizleiter im Körper";
   "Cherusker", not "Cherusker (Arminius)"; "Hochschule", not "Hochschule, kurz".
2. **Prefer the unexpected meaning.** EHE "Bevor", KANTE "Französischer Fußballspieler N’Golo …",
   FREI "CDU-Politiker aus Baden-Württemberg (*1973)", NASEN "Vorspringende Bauelemente", TIEFE
   "Bedeutungsgehalt", ER "Erbium (Abk.)", LASSEN "Aufgeben, aufhören".
3. **Go one level up, to the category.** REN "Zugtier", STEIN "Baustoff", SUPPE "Vorspeise",
   PILLEN "Arzneiform (Mz.)", AUDI "Deutscher Autohersteller", EROS "Griechische Gottheit".
4. **Names through a known bearer.** BEN "Vorname von Schauspieler Affleck", ALICE "Publizistin …
   Schwarzer", EGON "Vorname des DDR-Staatsoberhauptes Krenz", ANNE "Ehefrau von König
   Heinrich VIII.: … Boleyn".
5. **Keep the markers** "(Mz.)" and "(Abk.)", and regional ones in Duden's form ("(südd.)", "(österr.)", "(schweiz.)"); short, mostly 1–4 words (average 17 characters),
   occasionally one long, precise definition (HOEHE).
6. Plain synonyms are fine for about half the words (ERNENNEN "Berufen", SITTE "Brauch"), so the
   puzzle stays solvable; the hint word gets an ordinary clue (it is printed crossed out).

7. **Large grids (16 × 16) get slightly easier clues** (user's request after 010): twice as many
   words make the puzzle harder already. Keep the qualifier ("Römischer Kaiser", not "Kaiser"),
   prefer the common meaning over the unusual one ("Wasserstellen in der Wüste", not "Ruhepole"),
   and use unexpected meanings only for a few words.

Save the result as `puzzles/NNN/clues.json` and keep `clue-drafts.txt` out of it. The user may
want the puzzle page without the solution: build it with `--input solution=0` (see step 6).

### 4. Clue doc for the user

Put the drafts in a Claude Docs document so the user can choose. The pilot doc is
"Zuordnungs-Kreuzwort – Hinweise Nr. 001–003". Use one doc per batch, one `## Nr. NNN` section per
puzzle, and `### Waagerecht` / `### Senkrecht` subsections in `puzzle.json` order. Each word looks like this:

```
**ATOME** (5)

- [ ] Kleinste Bausteine der Materie
- [ ] Teilchen aus Kern und Hülle
- [ ] Gegenstand der Kernphysik
- [ ] Eigener Vorschlag: …
```

`python3 -I scripts/clue-drafts-to-md.py puzzles/NNN/puzzle.json puzzles/NNN/clue-drafts.txt` prints a
puzzle's section in this format (hint-word note included) and refuses drafts that contain their
answer. It can't catch shared stems (Rentier for REN), so still check those by eye.

The length is shown only in the doc, never in the PDF. Under the hint word's bold line, add the
italic note "*Lösungshilfe: Dieses Wort steht im Gitter, sein Hinweis erscheint im PDF
durchgestrichen.*" so the user knows that clue will appear crossed out. Ticked items show struck through in the doc;
the doc's intro explains that this means "selected".

### 5. Read the choices back

When the user says they are done, read the doc and write `puzzles/NNN/clues.json`:

`scripts/clue-doc-readback.py <saved docs read result> NNN` parses a full-doc `read` (view) result that
was saved to a file and prints each word's items with their ticked state, as JSON.
`scripts/clue-choices-to-json.py <saved docs read result> NNN` writes `puzzles/NNN/clues.json` from it,
and refuses on a missing or double tick, an empty own clue or a word mismatch.

```json
{"across": [{"word": "ATOME", "clue": "…"}, …], "down": [{"word": "…", "clue": "…"}, …]}
```

- Same order as `puzzle.json`; the Typst build asserts that the words match.
- A ticked "Eigener Vorschlag" with text wins over a ticked draft. The user may also have edited
  draft text in place; use the text as it stands.
- If a word has no tick or more than one, don't guess: list those words for the user.

**Swapping a word by hand.** The user may ask to replace one word after choosing clues (006: INNE →
ANNE). This is only safe when every changed letter sits in a cell that no crossing word uses; check
that first. Then edit `puzzle.json` (entry word, `solution` row, `solution_hash`), record the change
under `manual_edits`, and give the new word its clue in `clues.json`. A repeat from another puzzle
is fine when the user asks for it.

### 6. Build the PDFs

```bash
scripts/build.sh
```

This writes `puzzles/NNN/puzzle-NNN.pdf` (puzzle page and solution page), `puzzle-NNN-ohne-loesung.pdf`
(puzzle page only), `sammlung.pdf` (all puzzles,
then all solutions) and `sammlung-ohne-loesung.pdf` (all puzzles, no solutions). Puzzles
without `clues.json` get placeholder text, which is for layout review only and must never be
published. Render a page to PNG and look at it before handing PDFs over:

```bash
.tools/typst compile --root . --input nr=001 --format png --ppi 80 typst/einzeln.typ "/tmp/p-{p}.png"
```

### 7. Difficulty rating

After the user has solved or reviewed a puzzle, ask how hard it was (leicht / mittel / schwer), add
it to `puzzles/ratings.json`, and run `python3 -I scripts/puzzle-stats.py`. That rewrites
`puzzles/RATINGS.md`, a table of the ratings next to measurable properties (number of words, words
of ≤ 3 letters, average word length, cells in only one word, pre-filled cells). Use it to judge
whether generator settings make puzzles harder or easier.

### 8. Commit

Commit the puzzle directories, the updated block and approved lists and the PDFs together, and
push. `Cargo.lock` is tracked on purpose (reproducible fills).

## Other commands

- `zkw pattern --seed S --count N [--show K]`: generate N patterns and test-fill each, to measure the
  fill rate after changing pattern rules.
- `zkw index`: rebuild `puzzles/index.json`.
- `cargo test --release`: library and `zkw` tests, including golden seed values. If a seed test
  fails, existing puzzles would no longer reproduce; don't change the seed derivation.

## English puzzles ("Placement Crossword", since 2026-12)

Separate series in `puzzles-en/`, with its own word files in `wordlists-en/`:

- `top_english_words_lower_50000.txt`: frequency list from david47k/top-english-wordlists.
  `python3 -I scripts/english-wordlist.py` turns it into `wordlist-en.txt` (`WORD;SCORE`: top
  5,000 → 60, up to 20,000 → 55, rest → 50; entries with non-letters dropped).
- `blocklist-en.txt`, `approved-en.txt`: like the German lists. `extra-en.txt` does not exist on
  purpose, so the German element names are not merged in.
- `--min-score 55` (top 20,000 words, about 16,000 of 4–10 letters): the full 50,000 list fills
  easily but brings in obscure words (AEDES, SCLERA, …). The 10,000 list was too small: 0 of 8
  grids without short words filled.

```bash
E="--wordlist wordlists-en/wordlist-en.txt --blocklist wordlists-en/blocklist-en.txt \
   --approved wordlists-en/approved-en.txt --extra-words wordlists-en/extra-en.txt --min-score 55"
./target/release/zkw generate --seed 3000 --start N --count 1 --out puzzles-en \
   --series "Placement Crossword" --lang en $E
./target/release/zkw unchecked puzzles-en/NNN --blocklist wordlists-en/blocklist-en.txt --approved wordlists-en/approved-en.txt
./target/release/zkw refill puzzles-en/NNN $E
```

Word rules: for the first English puzzle the user allowed some comparatives, past tenses and
participles. Still rejected: fragments and prefixes (INTRA, PROTO), foreign words (ZEIT, ESPRIT),
obscure abbreviations, Roman numerals, very technical terms in easy puzzles (MUCOSA, UREA). The list
contains many fragments, so expect around 15–20 refill rounds at first; the blocklist shortens that.
`puzzle.json` carries `"lang": "en"`, which switches the PDF to English labels; `build.sh` writes
`puzzle-NNN.pdf` and `puzzle-NNN-without-solution.pdf` there.

**Easy English puzzles** (since English 002; 001 was still too hard): only the 5,000 most common
words (`--min-score 65`; scores are 70/65/60/55/50 for the top 2,500/5,000/10,000/20,000/rest)
and more black squares (`--min-blocks 26 --max-blocks 32 --min-entries 22 --max-patterns 60`).
Measured on 8 patterns: 2 filled with the top 5,000 (a failure costs only milliseconds, so trying
more patterns is cheap), 7 with the top 10,000 (`--min-score 60`). Clues: plain everyday
definitions or fill-in phrases.
Easy puzzles also pre-fill the most common letter (`--hint-letters 1`; the German default 4 picks
at random among the four most frequent).

**Symmetric grids** (since 013): `--symmetric` makes the block pattern 180° rotationally symmetric,
as in classic crosswords. 013 (16 × 16, 46 blocks) filled on the first pattern.
`--hint-exclude E` keeps E out of the pre-filled-letter choice (E is ~19% of all letters, nearly
twice as frequent as A; the user asked for another letter than E in 012).


## Hexagonal puzzles ("Zuordnungs-Wabenkreuzwort", since 2027-01)

A big hexagon (6 cells per side, 91 letters), words in three directions (Waagerecht, Aufwärts,
Abwärts), thick lines (bars) between cells instead of black squares; words of 4–7 letters.
Folder `puzzles-hex/`, template `typst/hex.typ`; `scripts/build.sh` builds `puzzle-NNN.pdf` and
`puzzle-NNN-ohne-loesung.pdf`. Background and measurements: PLAN.md, "Hexagonal grids".

```bash
./target/release/zkw hex-generate --seed 5000 --start N --count 1 \
   --series "Zuordnungs-Wabenkreuzwort" --hint-exclude E
./target/release/zkw unchecked puzzles-hex/NNN
./target/release/zkw hex-refill puzzles-hex/NNN      # grid settings come from puzzle.json
./target/release/zkw approve puzzles-hex/NNN
```

- Same word rules, blocklist and approved list as the German series; no word repeats across
  `puzzles/` and `puzzles-hex/` (both directions).
- Grid defaults (`zkw hex-generate --help`): 90–130 bars, no black hexagons, triple and single
  penalty 1, max length 7 (`--min-entry-len 4` as usual).
- `clues.json` has three lists: `across` (Waagerecht), `up` (Aufwärts), `down` (Abwärts).
