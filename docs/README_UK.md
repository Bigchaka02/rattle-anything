# Rattle Anything

**Переносьте код на [Rattle](https://github.com/anthropics/rattle) частинами й перевіряйте кожну частину за програмою, яку вона замінює.**

Rattle Anything записує, що робить програма, створює заготовку порту одного модуля на Rattle, подає йому ті самі вхідні дані й показує розбіжності. Працює на вашому комп'ютері, без облікового запису й телеметрії.

> Дослідницький прев'ю-випуск: Rattle не підтримується й не проходив аудиту безпеки. Збірку Rattle у цьому інструменті ще жодного разу не запускали зі справжнім компілятором.

## Встановлення

Потрібні Cargo з rustfmt і Clippy та компонувальник C. Компілятор Rattle необов'язковий: без нього порт збирає rustc.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Обмеження

- Успішна перевірка — це результат тестів, а не доказ.
- Збірка Rattle працює лише на Linux x86-64.
- Безпека пам'яті у збірці Rattle не гарантована, а паніка в ній завершує процес.

Це короткий переклад. Решта — в [англійському README](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
