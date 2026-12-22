# Rattle Anything

**Кодны өлешләп [Rattle](https://github.com/anthropics/rattle) теленә күчерегез һәм һәр өлешне ул алыштырган программа белән тикшерегез.**

Rattle Anything программаның нәрсә эшләгәнен яза, бер берәмлекнең Rattle порты өчен калып ясый, аңа шул ук керү мәгълүматларын бирә һәм аермаларны күрсәтә. Үз компьютерыгызда эшли, хисап язмасы да, телеметрия дә юк.

> Тикшеренү өчен алдан карау: Rattle хуплап торылмый һәм куркынычсызлык аудитын узмаган. Бу коралның Rattle җыелмасы чын компилятор белән беркайчан да эшләтелмәгән.

## Урнаштыру

rustfmt һәм Clippy белән Cargo һәм C бәйләүчесе кирәк. Rattle компиляторы мәҗбүри түгел: ул булмаса, портны rustc җыя.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Чикләүләр

- Узган тикшерү — сынау нәтиҗәсе, исбат түгел.
- Rattle җыелмасы x86-64 Linux'та гына эшли.
- Rattle җыелмасында хәтер куркынычсызлыгы гарантияләнми, андагы паника процессны туктата.

Бу кыскача тәрҗемә. Калганы [инглизчә README](../README.md) файлында.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
