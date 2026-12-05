# 阶段 1 / S1-06：应用偏好和 app-config 存储边界

RenameDesk 使用 Tauri PathResolver 的 per-user `app_config_dir()` 初始化 `AppState`，由 Rust 侧派生固定 `preferences.json` 路径；前端不能传绝对路径。应用偏好 DTO schemaVersion 当前为 1，包含 theme、language、执行前确认、递归导入、Hidden 项目、排序和扩展名过滤。

偏好读取结果区分 `first-run-defaults`、`loaded`、`migrated-from-v0` 和 `recovered-defaults`。没有文件时使用默认值但不自动创建文件；无版本旧格式迁移并写入 v1；损坏、超大或字段无效的文件回退默认但保留源文件；读取时及原子替换前均检查已知未来 schema 版本并拒绝覆盖。

保存前 Rust 重新验证 schema 与扩展过滤器，单个设置文件大小限制为 1 MiB。遵循同一锁协议的多个 RenameDesk 实例通过同目录持久锁文件串行化；在锁内使用同目录 `create_new` 临时文件，完整写入并 flush 后，在 Windows 使用 `MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH)` 替换，并于替换前重新检查已有 schema，拒绝覆盖已知未来版本。该锁不约束外部写入者。临时文件冲突有界重试；写入/替换失败尽力清理临时文件并返回不含本地路径的错误。偏好不包含用户文件路径；规则参数待规则领域稳定后另行决定是否放入独立版本化配置。

## 代码覆盖的验收场景

- 首次启动：读取默认值，不在用户数据目录创建文件。
- 保存后重启：读取相同设置并报告 `loaded`。
- v0 无版本文件：保留已知字段、补默认值、写入 v1 schema。
- 错误 JSON、错误类型、非法过滤器或超过大小上限：返回默认值并保持源文件内容不变。
- `schemaVersion` 大于当前版本：读取返回稳定 `UNSUPPORTED_VERSION`；保存时再次检查已知版本并拒绝覆盖原文件。
- 设置值带未知字段：拒绝静默舍弃，回退默认并保留原文件。
- 临时名占用：生成其他唯一临时名或有界失败，不覆盖已存在的临时文件。
- 替换遇到权限/占用错误：返回存储错误并尽力清理本次临时文件。

Rust 单元测试覆盖默认值、DTO序列化、保存往返、未版本迁移、损坏回退、读取和保存时的未来版本保护、超大文件保护、非法偏好拒绝及应用数据目录绑定；CI负责运行这些测试。按项目约定，本机不运行新编译、测试或构建。
