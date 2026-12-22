"""Small text and number utilities used by a log-processing tool."""

from collections import Counter

_CRC_TABLE = []
for _i in range(256):
    _c = _i
    for _ in range(8):
        _c = (0xEDB88320 ^ (_c >> 1)) if _c & 1 else (_c >> 1)
    _CRC_TABLE.append(_c)


def levenshtein(a, b):
    """Edit distance between two strings (insert, delete, substitute)."""
    if a == b:
        return 0
    if not a:
        return len(b)
    if not b:
        return len(a)
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cost = 0 if ca == cb else 1
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + cost))
        prev = cur
    return prev[-1]


def crc32(text):
    """CRC-32 (IEEE) of the UTF-8 bytes of text, as an unsigned int."""
    crc = 0xFFFFFFFF
    for byte in text.encode("utf-8"):
        crc = _CRC_TABLE[(crc ^ byte) & 0xFF] ^ (crc >> 8)
    return crc ^ 0xFFFFFFFF


def csv_split(line, sep=","):
    """Split one CSV line. Double quotes group fields; "" inside quotes is a quote."""
    if len(sep) != 1:
        raise ValueError("sep must be one character")
    fields, field, quoted, i = [], [], False, 0
    while i < len(line):
        ch = line[i]
        if quoted:
            if ch == '"':
                if i + 1 < len(line) and line[i + 1] == '"':
                    field.append('"')
                    i += 1
                else:
                    quoted = False
            else:
                field.append(ch)
        elif ch == '"':
            quoted = True
        elif ch == sep:
            fields.append("".join(field))
            field = []
        else:
            field.append(ch)
        i += 1
    if quoted:
        raise ValueError("unterminated quote")
    fields.append("".join(field))
    return fields


def top_words(text, k):
    """The k most common lowercase words, ties broken alphabetically, as [word, count] pairs."""
    if k < 0:
        raise ValueError("k must not be negative")
    words, cur = [], []
    for ch in text.lower():
        if ch.isalnum() or ch == "'":
            cur.append(ch)
        elif cur:
            words.append("".join(cur).strip("'"))
            cur = []
    if cur:
        words.append("".join(cur).strip("'"))
    counts = Counter(w for w in words if w)
    ranked = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))
    return [[w, n] for w, n in ranked[:k]]


def rle(text):
    """Run-length encode: 'aaab' -> '3a1b'."""
    out, prev, n = [], None, 0
    for ch in text:
        if ch == prev:
            n += 1
        else:
            if prev is not None:
                out.append(f"{n}{prev}")
            prev, n = ch, 1
    if prev is not None:
        out.append(f"{n}{prev}")
    return "".join(out)


def luhn_valid(digits):
    """Luhn checksum for a string of digits and spaces."""
    ds = [int(c) for c in digits if c.isdigit()]
    if len(ds) < 2 or any(not (c.isdigit() or c == " ") for c in digits):
        return False
    total = 0
    for i, d in enumerate(reversed(ds)):
        if i % 2:
            d *= 2
            if d > 9:
                d -= 9
        total += d
    return total % 10 == 0


def roman(n):
    """Roman numeral for 1..3999."""
    if not 1 <= n <= 3999:
        raise ValueError("out of range")
    table = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"),
             (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")]
    out = []
    for value, sym in table:
        while n >= value:
            out.append(sym)
            n -= value
    return "".join(out)


def histogram(values, buckets, lo, hi):
    """Count values into equal-width buckets over [lo, hi); values outside are dropped."""
    if buckets <= 0 or hi <= lo:
        raise ValueError("bad buckets or range")
    counts = [0] * buckets
    width = (hi - lo) / buckets
    for v in values:
        if lo <= v < hi:
            counts[min(int((v - lo) / width), buckets - 1)] += 1
    return counts
