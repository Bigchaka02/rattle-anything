# Rattle Anything

**コードを少しずつ [Rattle](https://github.com/anthropics/rattle) に移植し、置き換える元のプログラムと照らして確認します。**

Rattle Anything はプログラムの動作を記録し、1 つのユニットの Rattle 移植のひな形を作り、同じ入力を再生して違いを示します。手元のマシンで動き、アカウントもテレメトリもありません。

> 研究プレビュー: Rattle は保守されておらず、セキュリティ監査も受けていません。このツールの Rattle ビルドは、本物のコンパイラで動かしたことがありません。

## インストール

rustfmt と Clippy を含む Cargo と、C のリンカーが必要です。Rattle コンパイラは任意で、なければ rustc が移植をビルドします。

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## 制限

- チェックの合格はテスト結果であり、証明ではありません。
- Rattle ビルドは x86-64 Linux でのみ動きます。
- Rattle ビルドのメモリ安全性は保証されず、その中でパニックが起きるとプロセスが終了します。

これは短い翻訳です。続きは[英語の README](../README.md) にあります。

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
