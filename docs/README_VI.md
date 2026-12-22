# Rattle Anything

**Chuyển mã sang [Rattle](https://github.com/anthropics/rattle) từng phần một và kiểm tra từng phần với chương trình mà nó thay thế.**

Rattle Anything ghi lại những gì chương trình làm, tạo khung cho bản port Rattle của một đơn vị, chạy lại cùng các đầu vào và chỉ ra chỗ khác nhau. Nó chạy trên máy của bạn, không cần tài khoản và không có đo từ xa.

> Bản xem trước để nghiên cứu: Rattle không được bảo trì và chưa được kiểm toán bảo mật. Phần dựng bằng Rattle của công cụ này chưa từng chạy với trình biên dịch thật.

## Cài đặt

Cần Cargo có rustfmt và Clippy, cùng một trình liên kết C. Trình biên dịch Rattle là tùy chọn: nếu không có, rustc sẽ dựng bản port.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Giới hạn

- Kiểm tra đạt là kết quả thử nghiệm, không phải chứng minh.
- Bản dựng Rattle chỉ chạy trên Linux x86-64.
- Bản dựng Rattle không được bảo đảm an toàn bộ nhớ, và một panic trong đó sẽ kết thúc tiến trình.

Đây là bản dịch ngắn. Phần còn lại nằm trong [README tiếng Anh](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
