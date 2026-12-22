# Rattle Anything

**Portez du code vers [Rattle](https://github.com/anthropics/rattle), morceau par morceau, et vérifiez chacun par rapport au programme qu'il remplace.**

Rattle Anything enregistre ce que fait un programme, prépare le squelette d'un portage Rattle d'une unité, rejoue les mêmes entrées et montre les différences. Il s'exécute sur votre machine, sans compte ni télémétrie.

> Aperçu de recherche : Rattle n'est pas maintenu et n'a pas été audité. La compilation Rattle de cet outil n'a jamais tourné avec le vrai compilateur.

## Installation

Il faut Cargo avec rustfmt et Clippy, et un éditeur de liens C. Le compilateur Rattle est facultatif : sans lui, rustc compile le portage.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Limites

- Une vérification réussie est un résultat de test, pas une preuve.
- Une compilation Rattle ne tourne que sous Linux x86-64.
- La sûreté mémoire d'une compilation Rattle n'est pas garantie, et une panique y met fin au processus.

Ceci est une traduction courte. Le reste est dans le [README anglais](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
