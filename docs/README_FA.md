<div dir="rtl">

# Rattle Anything

**کد را تکه‌تکه به [Rattle](https://github.com/anthropics/rattle) منتقل کنید و هر تکه را با برنامه‌ای که جایگزینش می‌شود بسنجید.**

Rattle Anything رفتار برنامه را ضبط می‌کند، برای یک واحد اسکلت پورت Rattle می‌سازد، همان ورودی‌ها را دوباره اجرا می‌کند و تفاوت‌ها را نشان می‌دهد. روی دستگاه خودتان اجرا می‌شود، بدون حساب کاربری و بدون تله‌متری.

> پیش‌نمایش پژوهشی: Rattle نگهداری نمی‌شود و ممیزی امنیتی نشده است. ساخت Rattle در این ابزار هرگز با کامپایلر واقعی اجرا نشده است.

## نصب

به Cargo همراه با rustfmt و Clippy و یک لینکر C نیاز دارید. کامپایلر Rattle اختیاری است: بدون آن، rustc پورت را می‌سازد.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## محدودیت‌ها

- گذراندن بررسی نتیجهٔ آزمون است، نه اثبات.
- ساخت Rattle فقط روی لینوکس x86-64 اجرا می‌شود.
- ایمنی حافظه در ساخت Rattle تضمین نشده است و panic در آن فرایند را پایان می‌دهد.

این ترجمه‌ای کوتاه است. بقیه در [README انگلیسی](../README.md) است.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman

</div>
