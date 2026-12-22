package com.example.compute;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Small text and number utilities used by a log-processing tool. */
public final class Compute {
    private static final long[] CRC_TABLE = new long[256];

    static {
        for (int i = 0; i < 256; i++) {
            long c = i;
            for (int k = 0; k < 8; k++) {
                c = (c & 1) == 1 ? 0xEDB88320L ^ (c >>> 1) : c >>> 1;
            }
            CRC_TABLE[i] = c;
        }
    }

    private Compute() {}

    public static int levenshtein(String a, String b) {
        if (a.equals(b)) return 0;
        int[] ca = a.codePoints().toArray();
        int[] cb = b.codePoints().toArray();
        if (ca.length == 0) return cb.length;
        if (cb.length == 0) return ca.length;
        int[] prev = new int[cb.length + 1];
        for (int j = 0; j <= cb.length; j++) prev[j] = j;
        for (int i = 1; i <= ca.length; i++) {
            int[] cur = new int[cb.length + 1];
            cur[0] = i;
            for (int j = 1; j <= cb.length; j++) {
                int cost = ca[i - 1] == cb[j - 1] ? 0 : 1;
                cur[j] = Math.min(Math.min(prev[j] + 1, cur[j - 1] + 1), prev[j - 1] + cost);
            }
            prev = cur;
        }
        return prev[cb.length];
    }

    public static long crc32(String text) {
        long crc = 0xFFFFFFFFL;
        for (byte b : text.getBytes(StandardCharsets.UTF_8)) {
            crc = CRC_TABLE[(int) ((crc ^ (b & 0xFF)) & 0xFF)] ^ (crc >>> 8);
        }
        return crc ^ 0xFFFFFFFFL;
    }

    public static List<String> topWords(String text, int k) {
        if (k < 0) throw new IllegalArgumentException("k must not be negative");
        Map<String, Integer> counts = new HashMap<>();
        for (String raw : text.toLowerCase().split("[^\\p{L}\\p{N}']+")) {
            String w = raw.replaceAll("^'+|'+$", "");
            if (!w.isEmpty()) counts.merge(w, 1, Integer::sum);
        }
        List<Map.Entry<String, Integer>> ranked = new ArrayList<>(counts.entrySet());
        ranked.sort((x, y) -> x.getValue().equals(y.getValue()) ? x.getKey().compareTo(y.getKey()) : y.getValue() - x.getValue());
        List<String> out = new ArrayList<>();
        for (Map.Entry<String, Integer> e : ranked.subList(0, Math.min(k, ranked.size()))) {
            out.add(e.getKey() + "=" + e.getValue());
        }
        return out;
    }
}
