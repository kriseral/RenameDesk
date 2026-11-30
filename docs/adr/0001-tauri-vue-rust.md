# ADR-0001：采用 Tauri 2、Vue 3、TypeScript 与 Rust

**状态：accepted**（名称、平台与技术栈由项目方确认；实现细节仍需验证）

RenameDesk 只交付 Windows 桌面应用，核心需求是本地文件系统安全操作和桌面交互。项目确定采用 Tauri 2 + Vue 3 + TypeScript + Rust：Vue/TypeScript 负责界面，Rust 负责领域规则、预览校验和文件操作；不以跨平台发布为目标。

## 考虑过的方案

- **Electron + Web 前端 + Node**：生态成熟、团队容易上手，但运行时占用和 renderer/native 边界需要额外治理；本项目采用既定技术栈，不采用此方案。
- **.NET WPF/WinUI**：Windows 原生体验和工具链成熟，是 Windows-only 产品的可行方案；本项目因已确认 Rust + Vue 技术栈而不采用。
- **Tauri 2 + Vue + Rust（已选定）**：满足桌面 UI 与系统级文件操作的职责拆分，依赖 Rust 团队熟练度和 WebView2/打包链路验证。

## 后果

- 规则语义由 Rust 领域核心权威计算，前端只展示；浏览器 mock 用于 UI 测试，不提供第二套生产规则实现。
- 所有文件系统更改必须通过窄化的 Rust command API；不得从 UI 暴露任意 shell 或不受控文件写入。
- 轻量体积是测量指标，不是保证值；在工程骨架和发布阶段分别测量开发包与安装包。
- Windows 是唯一支持和发布目标；开发、测试、CI、安装包和帮助文档均围绕 Windows 验证。
- Rust/Tauri 团队熟练度、Windows WebView2、文件系统行为或打包链路若未通过 spike，应在深入实现前复核落地方案，但不自动扩大平台范围。
