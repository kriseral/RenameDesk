# 技术选型与系统架构

> 状态：技术栈与平台范围已确认；详细架构为建议方案  
> 适用范围：RenameDesk Windows 桌面应用。

## 1. 技术选型结论

**已确认采用 Tauri 2 + Vue 3 + TypeScript + Rust。**核心重命名规则、预览、校验、执行和撤销以 Rust 领域层作为权威实现；Vue 负责交互与展示，不复制会与后端漂移的生产规则实现。

| 层次 | 建议技术 | 用途与边界 |
|---|---|---|
| 桌面容器 | Tauri 2 | 原生窗口、系统集成、命令调用与安装包 |
| UI | Vue 3 + TypeScript + Vite | 工作台、规则配置、列表、帮助和设置 |
| UI 状态 | Pinia（或轻量组合式状态） | 清单、规则配置、设置、执行进度；不承载文件系统事实 |
| 领域核心 | Rust crate（应用内模块） | 规则执行、预览、平台名称校验、冲突分析、计划生成 |
| 文件操作 | Rust 标准库 + 明确封装的 filesystem adapter | 扫描、预检查、临时改名、恢复与撤销 |
| 持久化 | SQLite（Rust 内嵌构建）保存操作日志；版本化 JSON 保存偏好 | 为每步改名记录意图与结果；偏好文件独立、可迁移 |
| 测试 | Rust unit/integration tests；Vitest；必要时 Playwright/Tauri E2E | 领域规则、临时目录文件操作、UI交互和发行包验证 |
| CI/发布 | GitHub Actions | Windows 构建、测试、安装包验证与发布 |

## 2. 选型比较

| 方案 | 优点 | 代价/风险 | 结论 |
|---|---|---|---|
| **Tauri 2 + Vue + Rust** | 包体和资源占用可控；Rust 适合文件系统边界；符合已选定的技术栈 | 前后端边界、Rust 学习成本；Windows WebView2、系统集成和打包需验证 | **已选定**，以安全边界、轻量桌面形态和项目技术栈为依据 |
| Electron + Vue/React + Node | Web 生态成熟，调试和依赖资源丰富 | 运行时体积/内存通常更高；需认真收紧 Node 与 renderer 安全边界 | 团队已有 Electron 资产时可作为替代，但本项目不采用 |
| .NET WPF/WinUI | Windows 原生体验强；Windows 开发工具成熟 | 与已确认的 Rust + Vue 技术栈不同，需要另行维护技能与实现方案 | Windows-only 项目的可行备选，但本项目不采用 |

“轻量”应作为待测目标，而不是预先承诺某个安装包大小；最终体积受 WebView、Rust 依赖、安装器和目标平台影响。

## 3. 架构原则

1. **领域规则单一实现**：同一 Rust 规则引擎生成预览结果和执行计划；前端不自行复刻规则。
2. **文件系统事实由后端确认**：前端传入用户配置和选中项标识，执行前由 Rust 重读源状态、重新做冲突判断。
3. **计划与执行分离**：预览阶段产生不可变的 `RenamePlan`；执行入口只接收计划标识或版本及用户确认，不信任过期预览。
4. **操作日志先于破坏性步骤**：每个文件系统动作前持久化 intent，动作后持久化结果；崩溃后通过日志与磁盘状态对账。
5. **最小系统权限**：仅开放必要 Tauri commands；不暴露任意 shell 命令，不让 UI 直接调用任意路径文件 API。

## 4. 模块边界

```text
Vue UI
  ├─ views/              主工作台、设置、帮助、确认/结果对话框
  ├─ components/         规则面板、预览表、状态徽标、筛选工具栏
  ├─ stores/             页面状态、设置状态、执行进度
  └─ services/bridge     IPC 契约 + 浏览器测试用 mock
                │ invoke（DTO / 命令版本）
                ▼
Tauri command layer（`commands.rs`：参数解析、稳定错误映射）
  ├─ domain/             应用信息、偏好DTO；后续规则链/预览/计划
  ├─ errors.rs           版本化错误码和安全消息映射
  ├─ filesystem/         只读扫描/身份检查边界；后续执行适配
  ├─ journal/            批次/操作状态与日志接口边界
  ├─ settings/           版本化JSON偏好存储与迁移
  └─ state.rs             从Tauri app config目录创建应用状态
                │
                ▼
Windows filesystem + per-user Tauri app-config directory
```

### 4.1 建议目录结构

```text
src/
  components/
  views/
  stores/
  services/bridge.ts
  types/dto.ts
  i18n/
src-tauri/src/
  commands.rs             Tauri commands / 参数和错误映射
  errors.rs               schema-versioned IPC error DTO
  state.rs                应用状态和app-config路径绑定
  domain/
    app_info.rs           只读应用信息DTO
    settings.rs           版本化偏好DTO/校验
    filename.rs           Windows名称拆分/校验纯函数
  filesystem/mod.rs       Windows只读文件系统访问边界
  journal/mod.rs          批次/操作日志接口边界
  settings/mod.rs         JSON读写/迁移/恢复
  main.rs / lib.rs / build.rs
```

## 5. 领域对象与 IPC 契约

领域词汇和稳定含义见项目根目录 [`GLOSSARY.md`](../GLOSSARY.md)。推荐前后端 DTO 使用明确的 schema version，并在 Rust 侧做完整参数验证。

### 5.1 主要对象

- **RenameItem**：清单中的文件及其当前状态摘要。
- **RuleConfig**：启用的规则及参数；规则顺序采用产品定义的固定次序。
- **PreviewRow**：原路径、候选目标、参与标记和校验状态/原因。
- **RenamePlan**：经校验后确定的源—目标操作集合及其版本/来源状态。
- **RenameBatch**：一次用户确认并提交的执行记录，作为撤销和恢复边界。

### 5.2 命令边界（示例）

- `get_app_info()`：应用版本、Windows target 和 `schemaVersion`。
- `get_settings()`：返回版本化偏好及 `first-run-defaults / loaded / migrated-from-v0 / recovered-defaults` 状态。
- `save_settings(settings)`：Rust校验schema和字段后原子保存，返回持久化后的设置。
- 当前所有失败通过 `CommandError { schemaVersion, code, message, retryable }` 返回；未知前端异常降级为通用 `INTERNAL`，避免泄漏本地路径。
- `scan_paths(paths, options)`：后续只读扫描契约，返回条目摘要和逐项扫描结果。
- `build_preview(items, rules, participation)`：后续计算预览、校验和统计，返回 plan token/version。
- `execute_plan(plan_version, confirmation)`：后续重新核验磁盘状态后执行；返回每条操作结果。
- `undo_last_batch()`：后续验证对象状态并安全执行反向计划。
- `inspect_pending_recovery()` / `recover_pending(action)`：后续查询和处理未完成执行记录。

这些接口是拟定的逻辑契约，不要求一次实现全部命令；CLI 不应让 UI 自行提供最终目标路径并跳过后端校验。

## 6. 执行、日志与恢复设计

### 6.1 批次执行流程

1. **构造预览**：对每个条目应用规则链，生成候选目标名称和校验结果。
2. **执行前复核**：检查源对象仍存在、身份摘要未变化、目标未被外部占用；只接受当前预览版本。
3. **建立持久化批次**：保存批次、操作列表和恢复状态。
4. **暂存阶段**：将本批次需改名条目逐一移动到同目录的随机临时名称，动作前写入意图，动作后确认状态。
5. **落名阶段**：从临时名称移动到最终名称；成功后记录验证结果。
6. **完成或补偿**：全部成功后标记完成；失败时按日志逆序尝试恢复。不能安全恢复的项保持明确的中间状态并阻止盲目重试。

同目录临时名用于避免跨卷移动，并支持 A↔B 及更长的循环改名。临时名必须检查冲突并可重试生成；应用不得覆盖用户或其他进程创建的同名对象。

### 6.2 持久化策略

- **应用偏好：版本化 JSON**，保存在 Tauri per-user app-config 目录的 `preferences.json`；遵循同一锁协议的 RenameDesk 多实例使用同目录锁文件串行化写入，随后同目录写唯一临时文件、flush后用Windows replace-existing原语替换。无文件时使用默认值；未版本文件迁移至 schema v1；损坏文件回退默认但保留原文件；替换前复核已有schema，遇到未来schema版本返回 `UNSUPPORTED_VERSION` 且不覆盖。该锁不约束外部写入者。
- **操作日志：SQLite（后续阶段）**。阶段1只建立 journal模块与状态/接口边界；S4-02再实现schema、逐步操作日志、恢复和保留策略。日志不保存文件内容。
- 偏好设置不包含用户文件路径，不自动上传；错误消息不返回本地绝对路径。
- SQLite 事务无法与操作系统文件改名组成一个原子事务；恢复逻辑必须把“数据库状态”和“磁盘现状”结合判断，不能只相信单一状态字段。

### 6.3 撤销边界

撤销不是无条件覆盖：撤销前确认目标对象仍是该批次改出的对象、反向目标可用。如果外部程序更改、移动或替换了文件，拒绝覆盖并列出可继续处理的项。回滚/撤销以尽力恢复和安全停止为目标，不承诺在磁盘故障、强制断电或网络文件系统异常下永远复原。

## 7. 文件系统语义与安全策略

- MVP 仅重命名文件名，不移动目录；递归扫描目录不等于改名目录。
- 默认不跟随符号链接递归；跳过项应能被用户看见。
- 扩展名拆分规则必须书面定义并测试：例如 `.gitignore` 作为无扩展名名称；`archive.tar.gz` 默认保护最终后缀 `.gz`。规则不应把完整路径拼接成可覆盖父目录的目标。
- 文件名合法性与冲突检测按照实际目标卷/平台语义执行；Windows 保留设备名及尾随点/空格需要单独覆盖。
- 对网络盘、同步目录和外部并发改名采取保守策略；二次预检和逐步核验不能消除所有竞态，界面需说明这一点。
- 默认不收集遥测；诊断日志默认脱敏路径，用户主动导出诊断包时由用户检查内容。

## 8. 测试策略

| 层次 | 内容 |
|---|---|
| Rust 领域单测 | 规则顺序、扩展名、序号、非法名称、排序、冲突图、名称互换 |
| 文件系统集成测试 | 临时目录中的成功、权限错误、目标占用、大小写改名、回滚、撤销和恢复 |
| 前端测试 | 空状态、过滤/排序、规则配置、参与开关、进度与错误显示 |
| IPC/契约测试 | DTO 序列化、错误码、过期 plan 拒绝、命令输入校验 |
| 端到端验收 | 干净机器安装/卸载；人工执行照片批次；外部进程竞争改名；应用强制关闭后恢复 |
| 平台矩阵 | MVP 和后续版本均只支持 Windows；按确认的 Windows 版本与架构构建并验证 |

## 9. 关键技术风险与缓解

| 风险 | 缓解 |
|---|---|
| 预览与磁盘真实状态出现时间差 | 计划版本 + 执行前重新核验；任何不匹配均刷新预览或终止 |
| 文件系统语义因平台/卷而异 | 平台适配层；实际目录冲突探测；分平台测试；不能判断时保守失败 |
| 崩溃发生在两阶段操作中间 | SQLite 步骤日志；启动恢复向导；先对账再提供恢复动作 |
| 规则数增加导致 UI 复杂 | 先固定规则链和核心参数；高级规则分期；文档和单测同时更新 |
| Windows 安装包签名与分发信任 | 中 / 高 | MVP 前确认是否购买 Windows 代码签名证书；无签名发布时提供明确安装提示和校验方式 |

## 10. 需要在编码前确认的架构决策

- Windows 最低支持版本、是否支持 x64 之外的架构、安装包签名主体。
- 是否将“支持目录改名”和“Windows 右键菜单”放在 MVP 之后。
- 数据库日志默认保留批次数量、撤销时限与清理提示。
