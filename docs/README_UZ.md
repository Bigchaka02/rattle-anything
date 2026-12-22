# Rattle Anything

**Kodni bo'lakma-bo'lak [Rattle](https://github.com/anthropics/rattle) tiliga ko'chiring va har bir bo'lakni o'zi almashtiradigan dastur bilan tekshiring.**

Rattle Anything dastur nima qilishini yozib oladi, bitta birlikning Rattle porti uchun karkas yaratadi, unga xuddi shu kirishlarni beradi va farqlarni ko'rsatadi. O'z kompyuteringizda ishlaydi, hisob va telemetriya yo'q.

> Tadqiqot uchun dastlabki versiya: Rattle qo'llab-quvvatlanmaydi va xavfsizlik auditidan o'tmagan. Bu vositaning Rattle yig'ilishi haqiqiy kompilyator bilan hali ishga tushirilmagan.

## O'rnatish

rustfmt va Clippy bilan Cargo hamda C bog'lovchisi kerak. Rattle kompilyatori ixtiyoriy: u bo'lmasa, portni rustc yig'adi.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Cheklovlar

- O'tgan tekshiruv — sinov natijasi, isbot emas.
- Rattle yig'ilishi faqat x86-64 Linux'da ishlaydi.
- Rattle yig'ilishida xotira xavfsizligi kafolatlanmaydi, undagi panika jarayonni tugatadi.

Bu qisqa tarjima. Qolgani [inglizcha README](../README.md) faylida.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
