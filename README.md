# RenameDesk

RenameDesk 是一款仅面向 Windows 桌面端的本地批量文件重命名工具。用户可以在执行前预览每个文件的名称变化，检查非法名称与冲突，并在安全校验后批量执行重命名。

## 当前状态

项目目前处于**需求与架构准备阶段**，工作区已包含产品原型、需求设计、技术选型、项目计划和分阶段开发任务。应用源码将在需求基线确认后按计划实现。

## 已确认技术栈

- Tauri 2
- Vue 3
- TypeScript
- Rust
- Windows 桌面端（唯一目标平台）

## 文档

- [产品原型与需求设计](docs/01-prototype-requirements.md)
- [技术选型与系统架构](docs/02-technology-and-architecture.md)
- [项目计划书](docs/03-project-charter.md)
- [分阶段开发任务计划](docs/04-phased-development-plan.md)
- [领域词汇表](GLOSSARY.md)
- [ADR：桌面技术栈](docs/adr/0001-tauri-vue-rust.md)
- [ADR：持久化重命名操作日志](docs/adr/0002-persistent-rename-journal.md)

## 设计重点

1. 预览先于执行，参数变化不会直接修改磁盘。
2. Rust 领域核心统一负责规则、预览、校验、执行计划和恢复边界。
3. 执行前重新核验文件状态，防止过期预览覆盖外部变化。
4. 通过同目录临时名称和持久化步骤日志处理批次内互换、失败补偿和撤销。
5. 默认离线，不读取文件正文，不上传文件名或路径。

## 许可

许可证尚未确定。在许可证确认前，请勿将本项目代码、文档或素材作为可再分发软件使用。
