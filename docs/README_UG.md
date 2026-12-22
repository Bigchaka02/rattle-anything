<div dir="rtl">

# Rattle Anything

**كودنى بۆلەك-بۆلەك [Rattle](https://github.com/anthropics/rattle) غا كۆچۈرۈڭ ۋە ھەر بىر بۆلەكنى ئۇ ئالماشتۇرىدىغان پروگرامما بىلەن تەكشۈرۈڭ.**

Rattle Anything پروگراممىنىڭ نېمە قىلىدىغانلىقىنى خاتىرىلەيدۇ، بىر بىرلىكنىڭ Rattle پورتى ئۈچۈن قېلىپ ياسايدۇ، ئۇنىڭغا ئوخشاش كىرگۈزۈشلەرنى بېرىدۇ ۋە پەرقلەرنى كۆرسىتىدۇ. ئۆز كومپيۇتېرىڭىزدا ئىجرا بولىدۇ، ھېسابات ياكى تېلېمېتىرىيە يوق.

> تەتقىقات ئالدىن كۆرۈشى: Rattle ئاسرالمايدۇ ۋە بىخەتەرلىك تەكشۈرۈشىدىن ئۆتمىگەن. بۇ قورالنىڭ Rattle قۇراشتۇرۇشى ھەقىقىي كومپىلياتور بىلەن ئىجرا قىلىنىپ باقمىغان.

## ئورنىتىش

rustfmt ۋە Clippy بار Cargo ۋە C ئۇلىغۇچ كېرەك. Rattle كومپىلياتورى ئىختىيارىي: ئۇ بولمىسا پورتنى rustc قۇراشتۇرىدۇ.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## چەكلىمىلەر

- ئۆتكەن تەكشۈرۈش سىناق نەتىجىسى، ئىسپات ئەمەس.
- Rattle قۇراشتۇرۇشى پەقەت x86-64 Linux تا ئىجرا بولىدۇ.
- Rattle قۇراشتۇرۇشىنىڭ ئىچكى ساقلىغۇچ بىخەتەرلىكىگە كاپالەت يوق، ئۇنىڭدىكى panic جەرياننى توختىتىدۇ.

بۇ قىسقا تەرجىمە. قالغىنى [ئىنگلىزچە README](../README.md) دا.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman

</div>
