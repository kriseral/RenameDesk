# 开发状态

> 更新：2026-11-30

## 阶段

| 计划阶段 | 状态 | 证据/备注 |
|---|---|---|
| 阶段 0：需求与风险验证 | 进行中 | Windows x64、Hidden属性、重解析点、扩展名和非法名称规则已有可测试基线；纯逻辑边界测试通过。真实Windows目录属性、junction、文件系统Unicode碰撞、长路径、云占位符和最低Windows/WebView2版本仍需实机验证。 |
| 阶段 1：工程骨架 | 已完成 | Tauri/Vue/Rust骨架、只读app-info IPC、浏览器mock、前端/Rust契约测试及Windows CI已创建；前端类型检查、2项桥接测试、Vite生产构建、Rust测试、clippy、Tauri Windows x64 `--no-bundle`构建和WebView2 dev启动均验证通过。 |
| 阶段 2：扫描、规则与预览 | 进行中（文件名领域基线） | 已实现文件名拆分和Windows单组件候选名纯函数，10项Rust单测覆盖dotfile、多点扩展名、尾随点、设备保留名、非法字符、控制字符和Unicode不规范化；尚未实现目录扫描、占用冲突检测或完整规则预览。 |
| 阶段 3：工作台 UI | 未开始 | 现有页面是工程状态展示，不是最终重命名工作台。 |
| 阶段 4：安全执行与撤销 | 未开始 | 当前没有任何文件系统写入命令。 |

## 已实现的工程边界

- 前端通过 `src/services/appBridge.ts` 调用后端，不在 Vue 组件中直接散落 IPC。
- 浏览器模式返回稳定 mock；只有 Tauri runtime 才会调用 Rust command。
- Rust 当前只公开 `get_app_info`，不提供路径扫描、文件读取或文件改名命令。
- 应用能力只含 Tauri core 默认权限。
- Windows CI 覆盖前端类型检查/测试/构建、Rust格式和单测、clippy、Tauri桌面构建。
- `npm run tauri -- dev` 已在WebView2中完成编译并启动 `target\debug\renamedesk.exe`；Rust command/前端 bridge 有契约测试，尚未建立自动化窗口内点击断言。

## 当前开发机环境观察

- Node.js v22.14.0 与 npm 10.9.2 已可用。
- Windows x64；当前系统构建报告为 10.0.26100.3194，Tauri CLI 检测到 WebView2 149.0.4022.52。
- Rust stable `1.100.1`（`x86_64-pc-windows-msvc`）与 `cargo` 已安装；rustfmt/clippy 组件已添加。`src-tauri/Cargo.lock` 已锁定403个兼容包；Rust测试、clippy和Tauri构建均通过。
- Visual Studio Build Tools 2022 已安装；Tauri CLI 现检测到 `MSVC: Visual Studio Build Tools 2022`。

## 下一步

1. 在隔离测试目录验证Windows Hidden属性、junction/符号链接和重解析点根目录的真实扫描行为。
2. 实现只读目录扫描命令，返回逐项状态和跳过原因；默认不跟随任何重解析点，不包含文件写入操作。
3. 实现目标卷语义的冲突探测和批次占用模型，无法确认时保守标记冲突。
4. 再构建权威Rust规则链与预览DTO，并让前端使用后端结果。
5. 执行器、持久化操作日志、撤销和真实文件改名目前仍未实现。
