# 开发状态

> 更新：2026-12-05

## 阶段 1：工程骨架任务复核

| 任务 | 状态 | 交付 |
|---|---|---|
| S1-01 工程骨架 | 代码完成；CI待验证 | Tauri 2 + Vue 3 + TypeScript + Rust；Windows x64入口、WebView2窗口、Vite开发与生产资源配置。 |
| S1-02 IPC bridge / mock | 代码完成；CI待验证 | 前端唯一 `appBridge`；`get_app_info`、`get_settings`、`save_settings`；浏览器偏好mock可读写且复制隔离。 |
| S1-03 DTO/schema/错误码 | 代码完成；CI待验证 | AppInfo、AppSettings、SettingsLoadResult均带版本契约；CommandError有稳定码、可重试标记和路径脱敏消息；偏好输入按Value解析后映射稳定错误。 |
| S1-04 Rust模块边界 | 接口代码完成；CI待验证 | domain、errors、filesystem、journal、settings、state、commands边界分离；filesystem/journal目前只有领域类型与trait，没有扫描器或journal实现。 |
| S1-05 Windows CI | workflow配置完成；运行结果待验证 | Windows x64 CI包含npm ci、TypeScript/Vitest、Rust fmt/test/clippy及Tauri构建。 |
| S1-06 app data/偏好 | 代码与测试覆盖完成；CI待验证 | 偏好保存在Tauri app-config目录 `preferences.json`；schema v1、未版本v0迁移、损坏/过大文件回退且不覆盖、未来版本读取与保存时均拒绝覆盖、同目录持久锁及临时文件和Windows replace-existing替换。 |

## 本轮验证约定

用户要求阶段代码完成后不运行本地编译或构建检查，因此本次没有执行 `npm run check`、`npm test`、`npm run build`、`cargo fmt`、`cargo test`、`cargo clippy`、`cargo build` 或Tauri build。相关测试代码已补充，需交由Windows GitHub Actions验证；本机上一轮通过记录不能作为本轮新代码的验证证据。

## 阶段总览

| 计划阶段 | 状态 | 证据/备注 |
|---|---|---|
| 阶段 0：需求与风险验证 | 进行中 | Windows x64、Hidden属性、重解析点、扩展名和非法名称规则有可测试基线；真实Windows属性、卷Unicode碰撞、长路径、云占位符和最低Windows/WebView2版本仍需实机验证。 |
| 阶段 1：工程骨架 | 代码任务完成，CI待确认 | S1-01至S1-06均已有实现；本轮偏好/error/module代码尚未在本机编译或测试。 |
| 阶段 2：扫描、规则与预览 | 进行中（文件名领域基线） | 文件名拆分和Windows候选名纯函数已有10项Rust测试，上一轮曾通过；尚无目录扫描、冲突图或完整规则预览。 |
| 阶段 3：工作台 UI | 未开始 | 当前界面为工程/偏好状态原型，不是最终重命名工作台。 |
| 阶段 4：安全执行与撤销 | 未开始 | 不存在真实文件改名命令、SQLite journal实现或撤销流程。 |

## 已实现的工程边界

- 前端通过 `src/services/appBridge.ts` 调用后端，不在Vue组件中直接散落IPC；浏览器模式使用独立mock。
- Rust command层集中注册应用信息和设置命令，失败统一使用带schema版本的错误DTO。
- 偏好只写入Tauri app-config目录，不读取或保存用户文件路径；JSON损坏时回退默认且不覆盖原文件，未来版本拒绝覆盖。
- filesystem/journal定义只读访问与批次日志边界，尚没有用户目录扫描或文件系统写命令。
- 应用能力只含Tauri core默认权限；没有shell、扫描或改名权限。

## 当前开发机记录（最后核实：2026-12-03）

- Node.js v22.14.0 / npm 10.9.2、Rust stable 1.100.1（`x86_64-pc-windows-msvc`）、MSVC Build Tools 2022、WebView2 149.0.4022.52曾由 `tauri info`识别。
- 上一批工程骨架代码曾通过本机npm、Rust测试/clippy和Tauri构建；**本轮新增偏好/错误代码未进行本地编译或测试**。

## 下一步

1. 将阶段1分支推送，等待Windows CI验证本轮代码；不在本机运行编译检查。
2. 在隔离目录验证Hidden属性、junction/符号链接和显式重解析点根目录行为。
3. 实现只读目录扫描及逐项跳过原因，不跟随任何重解析点。
4. 实现目标卷语义冲突探测、批次占用模型和Rust权威预览DTO。
5. 执行器、SQLite日志、撤销和真实文件改名仍属后续阶段。
