# Rattle Anything

**Ilipat ang code sa [Rattle](https://github.com/anthropics/rattle) nang paisa-isang bahagi, at suriin ang bawat bahagi laban sa program na pinapalitan nito.**

Itinatala ng Rattle Anything ang ginagawa ng isang program, gumagawa ng balangkas ng Rattle port ng isang unit, inuulit ang parehong mga input at ipinapakita ang pagkakaiba. Tumatakbo ito sa sarili mong makina, walang account at walang telemetry.

> Research preview: walang nagme-maintain sa Rattle at wala pa itong security audit. Hindi pa kailanman napatakbo ang Rattle build ng tool na ito gamit ang totoong compiler.

## Pag-install

Kailangan ang Cargo na may rustfmt at Clippy, at isang C linker. Opsyonal ang Rattle compiler: kung wala ito, rustc ang magko-compile ng port.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Mga limitasyon

- Ang pumasang check ay resulta ng test, hindi patunay.
- Sa x86-64 Linux lang tumatakbo ang Rattle build.
- Hindi garantisado ang memory safety ng Rattle build, at tinatapos ng panic dito ang process.

Maikling salin ito. Nasa [Ingles na README](../README.md) ang iba pa.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
