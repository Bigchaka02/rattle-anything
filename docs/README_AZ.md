# Rattle Anything

**Kodu hissə-hissə [Rattle](https://github.com/anthropics/rattle) dilinə köçürün və hər hissəni əvəz etdiyi proqramla yoxlayın.**

Rattle Anything proqramın nə etdiyini qeyd edir, bir vahidin Rattle portu üçün karkas yaradır, eyni girişləri ona da verir və fərqləri göstərir. Öz kompüterinizdə işləyir, hesab və telemetriya yoxdur.

> Tədqiqat önbaxışı: Rattle dəstəklənmir və təhlükəsizlik auditindən keçməyib. Bu alətin Rattle yığması əsl kompilyatorla heç vaxt işə salınmayıb.

## Quraşdırma

rustfmt və Clippy ilə Cargo və C bağlayıcısı lazımdır. Rattle kompilyatoru məcburi deyil: olmasa, portu rustc yığır.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Məhdudiyyətlər

- Keçən yoxlama test nəticəsidir, sübut deyil.
- Rattle yığması yalnız x86-64 Linux-da işləyir.
- Rattle yığmasının yaddaş təhlükəsizliyinə zəmanət yoxdur və içindəki panika prosesi dayandırır.

Bu, qısa tərcümədir. Qalanı [ingiliscə README](../README.md) faylındadır.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
