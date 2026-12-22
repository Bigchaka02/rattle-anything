# Rattle Anything

**ย้ายโค้ดไปเป็น [Rattle](https://github.com/anthropics/rattle) ทีละส่วน แล้วตรวจแต่ละส่วนกับโปรแกรมเดิมที่มันมาแทน**

Rattle Anything บันทึกสิ่งที่โปรแกรมทำ สร้างโครงพอร์ต Rattle ของหนึ่งหน่วย เล่นอินพุตเดิมซ้ำ และแสดงจุดที่ต่างกัน ทำงานบนเครื่องของคุณ ไม่ต้องมีบัญชีและไม่มีการเก็บข้อมูลการใช้งาน

> รุ่นตัวอย่างเพื่อการวิจัย: Rattle ไม่มีผู้ดูแลและยังไม่ผ่านการตรวจสอบความปลอดภัย การบิลด์ด้วย Rattle ของเครื่องมือนี้ยังไม่เคยรันกับคอมไพเลอร์จริง

## ติดตั้ง

ต้องมี Cargo พร้อม rustfmt และ Clippy และตัวลิงก์ภาษา C คอมไพเลอร์ Rattle เป็นตัวเลือก: ถ้าไม่มี rustc จะคอมไพล์พอร์ตแทน

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## ข้อจำกัด

- การผ่านการตรวจเป็นผลการทดสอบ ไม่ใช่การพิสูจน์
- บิลด์ของ Rattle ทำงานบน Linux x86-64 เท่านั้น
- ไม่รับประกันความปลอดภัยของหน่วยความจำในบิลด์ของ Rattle และ panic ในนั้นจะจบโพรเซส

นี่คือฉบับแปลสั้น ส่วนที่เหลืออยู่ใน [README ภาษาอังกฤษ](../README.md)

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
