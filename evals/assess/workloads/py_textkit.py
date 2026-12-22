import json

import textkit

WORDS = ["alpha", "Beta", "gamma-ray", "o'neil", "x", "the", "MIXED case", "naïve", "1st", ""]
calls = [json.loads(line) for line in open("examples.jsonl", encoding="utf-8") if line.strip()]


def vary(value, i):
    if isinstance(value, bool):
        return value
    if isinstance(value, int):
        return value * (i % 7 + 1) - i
    if isinstance(value, float):
        return value * (i % 11 + 1) / 3.0 - i
    if isinstance(value, str):
        return f"{value} {WORDS[i % len(WORDS)]}{i}"
    return value


for i in range(40000):
    for c in calls:
        args = [vary(a, i) for a in c["args"]]
        try:
            getattr(textkit, c["fn"])(*args)
        except Exception:
            pass
