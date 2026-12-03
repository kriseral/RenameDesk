# RenameDesk

RenameDesk 是一款仅面向 Windows 桌面端的本地批量文件重命名工具。用户可以在执行前预览每个文件的名称变化，检查非法名称与冲突，并在安全校验后批量执行重命名。

## 当前状态

项目已完成**阶段 1 的最小工程骨架**，并开始阶段 2 的文件名领域建模。当前桌面原型可在 Windows WebView2 中启动，提供无破坏性的应用信息 IPC；Rust 已有文件名拆分和候选名称校验纯函数。**尚未实现目录扫描、实时预览、重命名或撤销，不会触碰用户文件。**偏好设置、app data 迁移、目录扫描和完整文件操作边界仍在计划中。

## 已确认技术栈

- Tauri 2
- Vue 3
- TypeScript
- Rust
- Windows 桌面端（首个构建目标为 x64 MSVC）

## 文档

- [产品原型与需求设计](docs/01-prototype-requirements.md)
- [技术选型与系统架构](docs/02-technology-and-architecture.md)
- [项目计划书](docs/03-project-charter.md)
- [分阶段开发任务计划](docs/04-phased-development-plan.md)
- [领域词汇表](GLOSSARY.md)
- [ADR：桌面技术栈](docs/adr/0001-tauri-vue-rust.md)
- [ADR：持久化重命名操作日志](docs/adr/0002-persistent-rename-journal.md)
- [ADR：Windows 文件系统安全边界](docs/adr/0003-windows-filesystem-safety-boundary.md)
- [开发进度与环境缺项](docs/development-status.md)

## 开发环境

- Windows x64
- Node.js 22.14.0（见 `.nvmrc`）与 npm
- Rust stable，目标 `x86_64-pc-windows-msvc`
- Microsoft C++ Build Tools 与 Windows SDK（Tauri Windows 开发依赖）
- WebView2 Runtime（现代 Windows 通常已安装；需在最低支持版本验收时另行验证）

## 安装与运行

```powershell
npm ci
npm run tauri -- dev
```

仅在浏览器中开发 UI（将使用明确标记的 mock 后端）：

```powershell
npm run dev
```

## 检查与测试

```powershell
npm run check
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run tauri -- build --no-bundle
```

完整 Windows 工程构建也由 `.github/workflows/ci.yml` 验证。

## 设计重点

1. 预览先于执行，参数变化不会直接修改磁盘。
2. Rust 领域核心统一负责规则、预览、校验、执行计划和恢复边界。
3. 执行前重新核验文件状态，防止过期预览覆盖外部变化。
4. 通过同目录临时名称和持久化步骤日志处理批次内互换、失败补偿和撤销。
5. 默认离线，不读取文件正文，不上传文件名或路径。

## 许可

许可证尚未确定。在许可证确认前，请勿将本项目代码、文档或素材作为可再分发软件使用。
