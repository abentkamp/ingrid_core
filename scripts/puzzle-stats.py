# Usage: python3 -I scripts/puzzle-stats.py
# Writes puzzles/RATINGS.md: the user's difficulty ratings (puzzles/ratings.json) next to measurable
# properties of each puzzle, to see what makes a puzzle hard.
import json, os
ratings = json.load(open("puzzles/ratings.json", encoding="utf-8"))
rows = []
for name in sorted(os.listdir("puzzles")):
    path = f"puzzles/{name}/puzzle.json"
    if not os.path.exists(path):
        continue
    p = json.load(open(path, encoding="utf-8"))
    entries = p["across"] + p["down"]
    lengths = [e["len"] for e in entries]
    grid = p["solution"]
    white = [(r, c) for r, row in enumerate(grid) for c, ch in enumerate(row) if ch != "#"]
    count = {}
    for e in entries:
        for i in range(e["len"]):
            rc = (e["row"] - 1, e["col"] - 1 + i) if e in p["across"] else (e["row"] - 1 + i, e["col"] - 1)
            count[rc] = count.get(rc, 0) + 1
    single = sum(1 for rc in white if count.get(rc, 0) == 1)
    rows.append([
        name, ratings.get(name, "–"), len(entries),
        sum(1 for n in lengths if n <= 3), f"{sum(lengths) / len(lengths):.1f}",
        f"{single} ({100 * single / len(white):.0f}%)",
        f"{p['revealed_count']} ({100 * p['revealed_count'] / len(white):.0f}%)",
        f"{p['hint_word']['word']} + {p['hint_letter']}",
    ])
head = ["Nr.", "Bewertung", "Wörter", "Wörter ≤ 3 Buchst.", "Ø Wortlänge",
        "Felder in nur einem Wort", "Vorgegebene Felder", "Lösungshilfe"]
lines = ["# Schwierigkeit der Rätsel", "",
         "Bewertung: Einschätzung nach dem Lösen (puzzles/ratings.json). Übrige Spalten aus puzzle.json,",
         "erzeugt mit `python3 -I scripts/puzzle-stats.py`.", "",
         "| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
lines += ["| " + " | ".join(str(x) for x in r) + " |" for r in rows]
open("puzzles/RATINGS.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("\n".join(lines))
