# Usage: python3 -I scripts/english-wordlist.py
# Converts wordlists-en/top_english_words_lower_50000.txt (one word per line, most frequent first)
# into wordlists-en/wordlist-en.txt in zkw's WORD;SCORE format. Score by frequency rank:
# top 2,500 -> 70, up to 5,000 -> 65, up to 10,000 -> 60, up to 20,000 -> 55, rest -> 50, so the filler prefers common words. Entries with
# anything but the letters a-z (abbreviations like "e.g.", "u.s.") are dropped.
import re
src = "wordlists-en/top_english_words_lower_50000.txt"
out = []
for rank, line in enumerate(open(src, encoding="utf-8"), start=1):
    w = line.strip()
    if not re.fullmatch(r"[a-z]+", w):
        continue
    score = 70 if rank <= 2500 else 65 if rank <= 5000 else 60 if rank <= 10000 else 55 if rank <= 20000 else 50
    out.append(f"{w.upper()};{score}")
open("wordlists-en/wordlist-en.txt", "w", encoding="utf-8").write("\n".join(out) + "\n")
print(len(out), "words")
