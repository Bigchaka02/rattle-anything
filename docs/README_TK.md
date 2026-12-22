# Rattle Anything

**Kody bölek-bölek [Rattle](https://github.com/anthropics/rattle) diline geçiriň we her bölegi onuň ornuny tutýan programmasy bilen barlaň.**

Rattle Anything programmanyň näme edýändigini ýazga alýar, bir birligiň Rattle porty üçin karkas döredýär, oňa şol bir girişleri berýär we tapawutlary görkezýär. Öz kompýuteriňizde işleýär, hasap we telemetriýa ýok.

> Barlag üçin deslapky wersiýa: Rattle goldanylmaýar we howpsuzlyk auditinden geçmedi. Bu guralyň Rattle ýygnagy hakyky kompilýator bilen heniz işledilmedi.

## Gurnamak

rustfmt we Clippy bilen Cargo hem-de C baglaýjysy gerek. Rattle kompilýatory hökman däl: ol bolmasa, porty rustc ýygnaýar.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Çäklendirmeler

- Geçen barlag synag netijesidir, subutnama däl.
- Rattle ýygnagy diňe x86-64 Linux-da işleýär.
- Rattle ýygnagynda ýadyň howpsuzlygyna kepil geçilmeýär, ondaky panika prosesi togtadýar.

Bu gysga terjime. Galany [iňlisçe README](../README.md) faýlynda.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
