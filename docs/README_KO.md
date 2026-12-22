# Rattle Anything

**코드를 조금씩 [Rattle](https://github.com/anthropics/rattle)로 옮기고, 대체하는 프로그램과 비교해 각 부분을 확인합니다.**

Rattle Anything은 프로그램의 동작을 기록하고, 한 단위의 Rattle 포트 뼈대를 만들고, 같은 입력을 재생해 차이를 보여 줍니다. 내 컴퓨터에서 실행되며 계정이나 원격 측정이 없습니다.

> 연구용 미리보기: Rattle은 유지 관리되지 않으며 보안 감사를 받지 않았습니다. 이 도구의 Rattle 빌드는 실제 컴파일러로 실행된 적이 없습니다.

## 설치

rustfmt와 Clippy가 포함된 Cargo와 C 링커가 필요합니다. Rattle 컴파일러는 선택 사항이며, 없으면 rustc가 포트를 빌드합니다.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## 한계

- 검사 통과는 테스트 결과이지 증명이 아닙니다.
- Rattle 빌드는 x86-64 Linux에서만 실행됩니다.
- Rattle 빌드의 메모리 안전성은 보장되지 않으며, 그 안에서 패닉이 나면 프로세스가 종료됩니다.

짧은 번역입니다. 나머지는 [영어 README](../README.md)에 있습니다.

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
