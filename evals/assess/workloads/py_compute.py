import random

import compute

rng = random.Random(7)
ALPHA = "abcdefghijklmnopqrstuvwxyz é'"
WORDS = ["error", "warn", "info", "disk", "full", "retry", "user's", "timeout", "Ok", "ok", "net", "db"]


def word(n):
    return "".join(rng.choice(ALPHA) for _ in range(n))


def csv_line():
    parts = []
    for _ in range(rng.randint(1, 8)):
        f = word(rng.randint(0, 10))
        if rng.random() < 0.3:
            f = '"' + f.replace('"', '""') + ',x"'
        parts.append(f)
    return ",".join(parts)


POOL = [
    (word(rng.randint(0, 24)), word(rng.randint(0, 24)), word(rng.randint(0, 200)), csv_line(),
     " ".join(rng.choice(WORDS) for _ in range(rng.randint(0, 60))), rng.randint(0, 6), word(rng.randint(0, 30)),
     rng.randint(1, 3999))
    for _ in range(400)
]

for i in range(15):
    for a, b, blob, line, text, k, run, n in POOL:
        compute.levenshtein(a, b)
        compute.crc32(blob)
        compute.csv_split(line)
        compute.top_words(text, k)
        compute.rle(run)
        compute.roman(n)
