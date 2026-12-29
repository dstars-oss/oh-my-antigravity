# oh-my-antigravity

以 **Skills** 与 **Plugins** 资产为核心、面向 Windows 的 Antigravity 开箱即用配置仓与配套 CLI 工具：

- **统一维护 Skills / Plugins 资产**：仓库顶层直接对齐 Antigravity 原生目录规范（`skills/`、`plugins/`），克隆仓库即可跨终端复用。
- **一键部署（`deploy`）**：支持 `copy`（便携分发）与 `link`（Windows 目录联接，修改即热生效）两种模式；默认将 Skills 部署到 `%USERPROFILE%\.agents\skills`，Plugins 部署到 `%USERPROFILE%\.gemini\config\plugins`。
- **调试与巡检（`debug` / `doctor`）**：校验 `SKILL.md` frontmatter、相对路径链接、`plugin.json`（JSONC）字段规范与冲突、检测部署漂移，并在本地 Language Server 运行时支持实时探测 `GetAllPlugins` 状态。
- **AntigravityPlus 启动器（`launch` / `install`）**：保留完整的进程级代理隔离（`[proxy]`）与一次性 Electron Node Inspector 字体注入（`[font]`）能力，不修改系统代理或 Antigravity 安装文件。

## 仓库结构

```text
oh-my-antigravity/
├── skills/                     # 独立 Skills 资产（每个子目录包含 SKILL.md，当前预留）
├── plugins/                    # Plugins 资产包（每个子目录包含 plugin.json）
│   ├── doc-craft/              # 结构化文档与演示汇报插件包（4 Skills + 2 Subagents + Rules）
│   │   ├── plugin.json
│   │   ├── rules/AGENTS.md
│   │   ├── agents/             # doc-fresh-reader / doc-exec-reviewer
│   │   └── skills/             # doc-architect / doc-coauthoring / doc-audit / doc-to-deck
│   ├── personal-prefs/         # 个人沟通与表达偏好插件包（Rules）
│   └── tech-design-craft/      # 技术需求设计与架构推导插件包（2 Skills + Rules）
│       ├── plugin.json
│       ├── rules/AGENTS.md
│       └── skills/             # tech-req-design / design-sheet-renderer
├── cli/                        # Rust CLI 与 Windows 启动器
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs             # CLI 入口（deploy / debug / launch / install）
│   │   ├── config.rs           # 分段式 TOML 配置（[antigravity]/[proxy]/[font]/[deploy]）
│   │   ├── assets.rs           # skills/ 与 plugins/ 扫描、解析与静态校验
│   │   ├── deploy.rs           # 一键部署引擎（copy / link / 托管清单）
│   │   ├── debug.rs            # 规范校验、漂移检测与 GetAllPlugins 实时探测
│   │   ├── json.rs             # 轻量 JSON / JSONC 解析
│   │   └── launcher/           # Windows 桌面启动器（代理隔离、字体注入、快捷方式）
│   └── tests/
├── config.example.toml         # 统一配置模板
└── README.md
```

## 内置资产

### Skills

当前留空（原独立 `doc-coauthoring` 已升级并迁入 `plugins/doc-craft`）。新增独立技能时在 `skills/<skill-dir>/` 下创建 `SKILL.md`。

### Plugins

| 目录 | 名称 | 组件 | 说明 |
| :--- | :--- | :--- | :--- |
| [plugins/doc-craft](plugins/doc-craft/README.md) | `doc-craft` | Skills: `doc-architect`, `doc-coauthoring`, `doc-audit`, `doc-to-deck`<br>Agents: `doc-fresh-reader`, `doc-exec-reviewer`<br>Rules: `rules/AGENTS.md` | 文档与演示汇报全链路插件：四层叙事骨架设计、三阶段文档共创、存量草稿金字塔审计重构、时间控页的逐页演讲脚本转译 |
| [plugins/personal-prefs](plugins/personal-prefs/README.md) | `personal-prefs` | Rules: `rules/AGENTS.md` | 个人沟通与日常协作偏好：翻译底层标识符、保留关键专有名词与扫读优先排版 |
| [plugins/tech-design-craft](plugins/tech-design-craft/README.md) | `tech-design-craft` | Skills: `tech-req-design`, `design-sheet-renderer`<br>Rules: `rules/AGENTS.md` | 技术需求设计与架构推导插件：四阶段交互门控、双树三级场景拆解、跨阶段业务共性单表横向推导（首建/打补丁/加约束）与零依赖富文本 Excel 交付 |

## 环境要求

- 64 位 Windows
- 已安装 Rust MSVC 工具链与 Visual Studio C++ 构建工具
- 已安装 Antigravity（若使用桌面启动器，默认路径 `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe`）
- 若启用启动器默认代理与字体，请确保本地代理监听（默认 `http://127.0.0.1:7897`）并安装汉仪唐美人与 `IntelHY`

## 快速开始：一键部署与调试

### 1. 编译 CLI

在仓库根目录执行：

```powershell
cargo build --manifest-path cli/Cargo.toml --release --locked
```

### 2. 一键部署 Skills & Plugins

```powershell
# 预览将要部署的资产与目标路径（不写入磁盘）
.\cli\target\release\oh-my-antigravity.exe deploy --dry-run

# 默认 copy 模式：复制到用户全局目录（适合跨终端稳定使用）
.\cli\target\release\oh-my-antigravity.exe deploy

# link 模式：创建 Windows 目录联接（免管理员权限，修改仓库文件立即热生效，适合调试）
.\cli\target\release\oh-my-antigravity.exe deploy --mode link
```

默认部署目标：
- **Skills 目录**：`%USERPROFILE%\.agents\skills\<name>`
- **Plugins 目录**：`%USERPROFILE%\.gemini\config\plugins\<name>`

> **安全边界**：`deploy` 会在目标目录写入 `.oh-my-antigravity-managed.toml` 记录托管条目。更新、清理（`--clean`）或裁剪（`--prune`）时**只会操作自身托管的条目**，绝不覆盖或删除你手工安装的 Skill/Plugin（如 `shuorenhua`、`obsidian` 等），也**不会修改 `~/.gemini/config/config.json`**。

### 3. 调试与状态巡检（`debug` / `doctor`）

```powershell
# 校验仓库资产规范 + 检查部署同步/漂移状态
.\cli\target\release\oh-my-antigravity.exe debug

# 严格模式（存在 warning 也返回非零退出码，适合提交前检查）
.\cli\target\release\oh-my-antigravity.exe doctor --strict

# 若本地 Language Server 正在运行，强制探测实时加载状态
.\cli\target\release\oh-my-antigravity.exe debug --live
```

常用过滤与维护参数：

```powershell
# 仅部署或调试 skills / plugins
.\cli\target\release\oh-my-antigravity.exe deploy --only skills
.\cli\target\release\oh-my-antigravity.exe debug --only plugins

# 仅操作指定资产
.\cli\target\release\oh-my-antigravity.exe deploy --name doc-craft --mode link

# 同步并清理已从仓库移除的托管条目
.\cli\target\release\oh-my-antigravity.exe deploy --prune

# 移除所有由 oh-my-antigravity 托管部署的资产（link 模式下仅卸载联接，不删除仓库源文件）
.\cli\target\release\oh-my-antigravity.exe deploy --clean
```

## AntigravityPlus 桌面启动器

原有代理隔离、一次性 Electron Node Inspector 字体注入、原生图标提取和快捷方式安装功能完整保留：

```powershell
# 安装到开始菜单（自动在 %LOCALAPPDATA%\oh-my-antigravity\config.toml 生成默认配置）
.\cli\target\release\oh-my-antigravity.exe install

# 或输出到便携目录（不修改开始菜单）
.\cli\target\release\oh-my-antigravity.exe install --output-dir .\dist

# 直接启动（省略子命令默认执行 launch）
.\cli\target\release\oh-my-antigravity.exe launch --dry-run
.\cli\target\release\oh-my-antigravity.exe launch
```

## 配置文件参考（`config.toml`）

完整带注释模板见仓库根目录的 [config.example.toml](config.example.toml)。所有配置项均为可选，未知字段会被严格拒绝。

未传入 `--config` 时自动按以下顺序查找配置：
1. `<oh-my-antigravity.exe 所在目录>\config.toml`
2. `%LOCALAPPDATA%\oh-my-antigravity\config.toml`
3. 内置默认值

| 配置段 | 说明 |
| :--- | :--- |
| `[antigravity]` | 自定义 `Antigravity.exe` 路径（`exe`） |
| `[proxy]` | 进程级代理开关（`enabled`）、地址（`server`）、绕过列表（`no_proxy`）、环境变量注入与 `language_server.exe` 校验 |
| `[font]` | Electron Inspector 一次性注入 UI 字体（`family`）与等宽字体（`mono_family`） |
| `[deploy]` | 仓库源路径（`source`）、默认模式（`mode = "copy" \| "link"`）、目标目录（`skills_dir` / `plugins_dir`）、白名单/黑名单（`include_*` / `exclude_*`）与自动裁剪（`prune`） |

## 命令行参考

```text
oh-my-antigravity [-c|--config <PATH>] [--dry-run]
oh-my-antigravity launch [-c|--config <PATH>] [--dry-run]
oh-my-antigravity install [-c|--config <PATH>] [--output-dir <DIRECTORY>] [--dry-run]
oh-my-antigravity deploy [--source <DIR>] [--mode copy|link] [--skills-dir <DIR>]
                         [--plugins-dir <DIR>] [--only skills|plugins] [--name <NAME>]...
                         [--prune] [--clean] [--force] [-c|--config <PATH>] [--dry-run]
oh-my-antigravity debug|doctor [--source <DIR>] [--skills-dir <DIR>] [--plugins-dir <DIR>]
                               [--only skills|plugins] [--name <NAME>]...
                               [--live] [--ls-address <HOST:PORT>] [--strict]
                               [-c|--config <PATH>]
```

## 开发与验证

```powershell
cargo fmt --manifest-path cli/Cargo.toml --check
cargo clippy --manifest-path cli/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path cli/Cargo.toml --locked
cargo run --manifest-path cli/Cargo.toml -- debug --strict
cargo run --manifest-path cli/Cargo.toml -- deploy --dry-run
```
