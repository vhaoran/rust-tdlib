## 编码规范
- 所有代码注释使用中文
- 使用 Rust Edition 2021
- 错误处理使用代码中通用作法
## 常用命令
- 构建：cargo build --release
- 测试：cargo test
- Lint：cargo clippy -- -D warnings
## 项目说明
- 这是一个类库，修改时尽量不要修改外部的调用 ，因为有数10万行代码在使用它
- 这个项目依赖的外部项目: /Users/whr/rust/rust-tdlib
- 这个项目参考内容：/Users/whr/td/td/
## 代码改动说明
- 每次修改代码后，都需要运行测试和 Lint 来确保代码质量
- 如何有测试代码，放在本单元的 mod t{}中，不要另开一个文件
- 测度代码中最好有println!("{:#?}"),输出每交的结果

