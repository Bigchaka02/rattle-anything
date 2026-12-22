package com.example.compute;

import java.util.Random;

public final class Bench {
    public static void main(String[] args) {
        Random rng = new Random(7);
        String alpha = "abcdefghijklmnopqrstuvwxyz é'";
        String[] words = {"error", "warn", "info", "disk", "full", "retry", "user's", "timeout", "Ok", "ok", "net", "db"};
        int n = 400;
        String[] a = new String[n], b = new String[n], blob = new String[n], text = new String[n];
        int[] k = new int[n];
        for (int i = 0; i < n; i++) {
            a[i] = word(rng, alpha, rng.nextInt(25));
            b[i] = word(rng, alpha, rng.nextInt(25));
            blob[i] = word(rng, alpha, rng.nextInt(201));
            StringBuilder t = new StringBuilder();
            int m = rng.nextInt(61);
            for (int j = 0; j < m; j++) t.append(j == 0 ? "" : " ").append(words[rng.nextInt(words.length)]);
            text[i] = t.toString();
            k[i] = rng.nextInt(7);
        }
        for (int r = 0; r < 1500; r++) {
            for (int i = 0; i < n; i++) {
                Compute.levenshtein(a[i], b[i]);
                Compute.crc32(blob[i]);
                Compute.topWords(text[i], k[i]);
            }
        }
    }

    private static String word(Random rng, String alpha, int len) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < len; i++) s.append(alpha.charAt(rng.nextInt(alpha.length())));
        return s.toString();
    }
}
