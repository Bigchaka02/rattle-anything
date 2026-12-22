# Rattle Anything

**Leve código para [Rattle](https://github.com/anthropics/rattle), uma parte de cada vez, e confira cada parte com o programa que ela substitui.**

O Rattle Anything grava o que um programa faz, cria o esqueleto de um port em Rattle de uma unidade, repete as mesmas entradas e mostra as diferenças. Roda na sua máquina, sem conta nem telemetria.

> Prévia de pesquisa: o Rattle não é mantido nem passou por auditoria de segurança. A compilação com Rattle desta ferramenta nunca rodou com o compilador real.

## Instalação

É preciso ter o Cargo com rustfmt e Clippy e um linker C. O compilador Rattle é opcional: sem ele, o rustc compila o port.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Limites

- Uma verificação aprovada é um resultado de teste, não uma prova.
- Uma compilação com Rattle só roda em Linux x86-64.
- Uma compilação com Rattle não tem segurança de memória garantida, e um panic nela encerra o processo.

Esta é uma tradução curta. O resto está no [README em inglês](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
