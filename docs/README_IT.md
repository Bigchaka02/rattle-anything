# Rattle Anything

**Porta il codice in [Rattle](https://github.com/anthropics/rattle), un pezzo alla volta, e verifica ogni pezzo con il programma che sostituisce.**

Rattle Anything registra ciò che fa un programma, crea lo scheletro di un port in Rattle di un'unità, ripete gli stessi input e mostra le differenze. Gira sul tuo computer, senza account né telemetria.

> Anteprima di ricerca: Rattle non è mantenuto e non ha avuto un audit di sicurezza. La build Rattle di questo strumento non è mai stata eseguita con il vero compilatore.

## Installazione

Servono Cargo con rustfmt e Clippy e un linker C. Il compilatore Rattle è facoltativo: senza, il port lo compila rustc.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Limiti

- Un controllo superato è l'esito di un test, non una dimostrazione.
- Una build Rattle gira solo su Linux x86-64.
- La sicurezza della memoria di una build Rattle non è garantita, e un panic al suo interno termina il processo.

Questa è una traduzione breve. Il resto è nel [README in inglese](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
