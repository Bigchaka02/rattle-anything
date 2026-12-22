# Rattle Anything

**Lleva código a [Rattle](https://github.com/anthropics/rattle), pieza a pieza, y comprueba cada una con el programa al que sustituye.**

Rattle Anything graba lo que hace un programa, crea el esqueleto de un port a Rattle de una unidad, repite las mismas entradas y muestra las diferencias. Se ejecuta en tu máquina, sin cuenta ni telemetría.

> Versión preliminar de investigación: Rattle no tiene mantenimiento ni auditoría de seguridad. La compilación con Rattle de esta herramienta nunca se ha ejecutado con el compilador real.

## Instalación

Hace falta Cargo con rustfmt y Clippy, y un enlazador de C. El compilador de Rattle es opcional: sin él, rustc compila el port.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Límites

- Una comprobación superada es el resultado de una prueba, no una demostración.
- Una compilación con Rattle solo funciona en Linux x86-64.
- La seguridad de memoria de una compilación con Rattle no está garantizada, y un panic en ella termina el proceso.

Esta es una traducción breve. El resto está en el [README en inglés](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
