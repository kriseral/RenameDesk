# 开发状态

> 更新：2026-11-30

## 阶段

| 计划阶段 | 状态 | 证据/备注 |
|---|---|---|
| 阶段 0：需求与风险验证 | 进行中 | Windows x64 作为首个构建目标；目录扫描和文件名语义写入需求假设，仍需真实 Windows 文件系统测试。最低 Windows/WebView2 版本、长路径、云占位符和大小写敏感目录行为尚未锁定。 |
| 阶段 1：工程骨架 | 已完成（骨架验收） | Tauri/Vue/Rust骨架、只读app-info IPC、浏览器mock、前端/Rust契约测试及Windows CI已创建；前端类型检查、2项桥接测试、Vite生产构建、Rust 2项单测、clippy和Tauri Windows x64 `--no-bundle`构建均通过。生成 `src-tauri/target/release/renamedesk.exe`。 |
| 阶段 2：扫描、规则与预览 | 未开始 | 下一阶段；开始扫描前必须验证 Hidden 属性和所有重解析点策略。 |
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

1. 保持阶段0扫描安全边界测试：在隔离目录验证Hidden属性、junction/符号链接、设备保留名、多点扩展名、Unicode和大小写敏感目录。
2. 为阶段2实现只读扫描命令，先返回逐项状态和跳过原因；不得在扫描命令中混入文件写入。
3. 冻结扩展名拆分、名称合法性和冲突模型后，为Rust领域层添加样例驱动测试。
4. 再设计预览DTO和参与状态，确保前端表格使用Rust权威计算而不是复制规则。
5. 目录扫描、规则预览和安全执行仍未开始，当前构建不提供真实改名能力。
