# Rattle Anything

**Pindahkan kode ke [Rattle](https://github.com/anthropics/rattle) sebagian demi sebagian, dan periksa setiap bagian terhadap program yang digantikannya.**

Rattle Anything merekam apa yang dilakukan program, membuat kerangka port Rattle untuk satu unit, memutar ulang masukan yang sama, dan menunjukkan perbedaannya. Berjalan di komputer Anda, tanpa akun atau telemetri.

> Pratinjau riset: Rattle tidak dipelihara dan belum diaudit keamanannya. Build Rattle dari alat ini belum pernah dijalankan dengan kompiler yang sebenarnya.

## Pemasangan

Memerlukan Cargo dengan rustfmt dan Clippy, serta linker C. Kompiler Rattle bersifat opsional: tanpanya, rustc yang mengompilasi port.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Batasan

- Pemeriksaan yang lulus adalah hasil pengujian, bukan pembuktian.
- Build Rattle hanya berjalan di Linux x86-64.
- Keamanan memori build Rattle tidak dijamin, dan panic di dalamnya mengakhiri proses.

Ini terjemahan singkat. Selebihnya ada di [README bahasa Inggris](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
