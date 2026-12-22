# Rattle Anything

**把代码一块一块地移植到 [Rattle](https://github.com/anthropics/rattle)，并用被替换的程序检查每一块。**

Rattle Anything 记录程序的行为，为一个单元生成 Rattle 移植的骨架，用同样的输入重放，并指出两者的差异。它在本机运行，无需账号，也没有遥测。

> 研究预览：Rattle 无人维护，也未经安全审计。本工具的 Rattle 构建从未用真正的编译器运行过。

## 安装

需要带 rustfmt 和 Clippy 的 Cargo，以及 C 链接器。Rattle 编译器是可选的：没有它时由 rustc 编译移植代码。

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## 限制

- 检查通过是测试结果，不是证明。
- Rattle 构建只能在 x86-64 Linux 上运行。
- Rattle 构建不保证内存安全，其中的 panic 会终止进程。

这是简短译文，其余内容见[英文 README](../README.md)。

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
