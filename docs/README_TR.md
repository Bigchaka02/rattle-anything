# Rattle Anything

**Kodu parça parça [Rattle](https://github.com/anthropics/rattle)'a çevirin ve her parçayı yerini aldığı programla karşılaştırın.**

Rattle Anything bir programın ne yaptığını kaydeder, bir birimin Rattle port'u için iskelet hazırlar, aynı girdileri ona da verir ve ikisinin nerede ayrıldığını gösterir. Kendi makinenizde çalışır; hesap ya da telemetri yoktur.

> Araştırma önizlemesi: Rattle'ın bakımı ve güvenlik denetimi yok. Bu aracın Rattle derlemesi gerçek derleyiciyle hiç çalıştırılmadı.

## Kurulum

Cargo (rustfmt ve Clippy ile) ve bir C bağlayıcısı gerekir. Rattle derleyicisi isteğe bağlıdır: yoksa port'u rustc derler.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Sınırlar

- Geçen bir kontrol test sonucudur, kanıt değildir.
- Rattle derlemesi yalnızca x86-64 Linux'ta çalışır.
- Rattle derlemesinin bellek güvenliği garanti değildir; içindeki bir panic süreci sonlandırır.

Bu kısa bir çeviridir. Gerisi [İngilizce README](../README.md)'de.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
