# Rattle Anything

**把程式碼一塊一塊地移植到 [Rattle](https://github.com/anthropics/rattle)，並用被取代的程式檢查每一塊。**

Rattle Anything 記錄程式的行為，為一個單元產生 Rattle 移植的骨架，用同樣的輸入重播，並指出兩者的差異。它在本機執行，不需要帳號，也沒有遙測。

> 研究預覽：Rattle 無人維護，也未經安全稽核。本工具的 Rattle 建置從未用真正的編譯器執行過。

## 安裝

需要含 rustfmt 和 Clippy 的 Cargo，以及 C 連結器。Rattle 編譯器是選用的：沒有它時由 rustc 編譯移植的程式碼。

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## 限制

- 檢查通過是測試結果，不是證明。
- Rattle 建置只能在 x86-64 Linux 上執行。
- Rattle 建置不保證記憶體安全，其中的 panic 會結束行程。

這是簡短譯文，其餘內容請見[英文 README](../README.md)。

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
