<div dir="rtl">

# Rattle Anything

**انقل الشيفرة إلى [Rattle](https://github.com/anthropics/rattle) جزءًا بعد جزء، وتحقق من كل جزء بمقارنته بالبرنامج الذي يحل محله.**

يسجّل Rattle Anything ما يفعله البرنامج، وينشئ هيكل نقل وحدة واحدة إلى Rattle، ويعيد تشغيل المدخلات نفسها عليها، ويبيّن مواضع الاختلاف. يعمل على جهازك، بلا حساب ولا قياس عن بُعد.

> معاينة بحثية: لا تتوفر صيانة لـ Rattle ولم يخضع لتدقيق أمني. لم يُشغَّل بناء Rattle في هذه الأداة قط بالمصرّف الحقيقي.

## التثبيت

تحتاج إلى Cargo مع rustfmt وClippy، وإلى رابط C. مصرّف Rattle اختياري: من دونه يبني rustc الشيفرة المنقولة.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## القيود

- اجتياز الفحص نتيجة اختبار، وليس برهانًا.
- يعمل بناء Rattle على Linux x86-64 فقط.
- سلامة الذاكرة في بناء Rattle غير مضمونة، وأي panic فيه ينهي العملية.

هذه ترجمة مختصرة. البقية في [README بالإنجليزية](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman

</div>
