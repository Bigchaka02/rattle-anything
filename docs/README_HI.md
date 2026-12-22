# Rattle Anything

**कोड को टुकड़ों में [Rattle](https://github.com/anthropics/rattle) में बदलें और हर टुकड़े को उस प्रोग्राम से जाँचें जिसकी जगह वह लेता है।**

Rattle Anything रिकॉर्ड करता है कि प्रोग्राम क्या करता है, एक यूनिट के Rattle पोर्ट का ढाँचा बनाता है, वही इनपुट दोबारा चलाता है और अंतर दिखाता है। यह आपकी मशीन पर चलता है, बिना खाते और बिना टेलीमेट्री के।

> शोध पूर्वावलोकन: Rattle का रखरखाव नहीं होता और उसका सुरक्षा ऑडिट नहीं हुआ है। इस टूल का Rattle बिल्ड असली कंपाइलर के साथ कभी नहीं चलाया गया।

## इंस्टॉल

rustfmt और Clippy के साथ Cargo और एक C लिंकर चाहिए। Rattle कंपाइलर वैकल्पिक है: उसके बिना rustc पोर्ट को कंपाइल करता है।

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## सीमाएँ

- पास हुई जाँच एक टेस्ट का नतीजा है, प्रमाण नहीं।
- Rattle बिल्ड केवल x86-64 Linux पर चलता है।
- Rattle बिल्ड में मेमोरी सुरक्षा की गारंटी नहीं है, और उसमें panic होने पर प्रोसेस बंद हो जाती है।

यह छोटा अनुवाद है। बाकी [अंग्रेज़ी README](../README.md) में है।

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
