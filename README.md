# oh-my-antigravity

Windows 上的 Antigravity 配置文件驱动启动器。通过 `config.toml` 统一描述启动行为，并通过 **AntigravityPlus** 快捷方式或命令行启动 Antigravity。当前版本提供进程级独立代理能力，让本次启动的应用及支持代理环境变量的子进程（如 `language_server.exe`）走指定本地代理，而**不修改** Windows 系统代理、用户环境变量或 Antigravity 安装文件；原有 Antigravity 快捷方式照常使用。

配置采用分段式 TOML 结构，方便后续平滑扩展更多能力（例如字体配置等），无需堆砌命令行参数。

## 特性

- **配置文件驱动与可扩展设计**：通过 `[antigravity]`、`[proxy]` 等配置段统一管理启动参数，后续功能扩展可直接新增配置段；启用严格字段校验，拒绝未知字段，避免拼写错误静默失效。
- **进程级代理隔离**：仅为本次启动的 `Antigravity.exe` 注入 Chromium 代理参数与进程环境变量，退出即失效；也可在配置中将 `[proxy].enabled` 设为 `false` 关闭代理注入。
- **独立入口与原生图标**：从本机 `Antigravity.exe` 提取原始多尺寸图标，生成独立的 `AntigravityPlus.lnk` 快捷方式，并绑定对应配置文件。
- **防重复启动**：若当前 Windows 会话已有 `Antigravity.exe` 运行，拒绝重复拉起并提示先完全退出，避免复用旧进程导致配置未生效。
- **无残留控制台**：以分离模式启动 `Antigravity.exe` 并断开标准输入/输出继承；校验完成后启动器自动退出，控制台窗口随之关闭。
- **后端环境校验**：启动后只读核对直接子进程 `language_server.exe` 是否继承了预期的代理环境变量，不记录无关环境变量内容。

## 环境要求

- 64 位 Windows
- 已安装 Antigravity（默认路径 `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe`）
- 已安装 Rust MSVC 工具链与 Visual Studio C++ 构建工具
- 若启用代理（默认开启），本地代理服务需正在监听（默认 `http://127.0.0.1:7897`）

## 快速开始

### 方式一：安装到开始菜单（推荐）

在项目根目录打开 PowerShell，编译并安装：

```powershell
cargo build --release --locked
.\target\release\oh-my-antigravity.exe install
```

首次安装且未指定 `--config` 时，会自动在 `%LOCALAPPDATA%\oh-my-antigravity\config.toml` 生成默认配置文件（若文件已存在则会保留原有内容，不会覆盖），并将 `launch --config <绝对路径>` 写入开始菜单中的 `AntigravityPlus.lnk`。

如需修改代理地址或 `Antigravity.exe` 路径，直接编辑 `%LOCALAPPDATA%\oh-my-antigravity\config.toml` 即可，无需重新生成快捷方式。

确认代理已在目标地址监听，**完全退出**已打开的 Antigravity，然后从开始菜单启动 **AntigravityPlus**。

### 方式二：输出到便携目录（不写入开始菜单）

如果希望把启动器、图标、配置文件和快捷方式集中放在指定目录（例如 `.\dist`）：

```powershell
cargo run --release --locked -- install --output-dir .\dist
```

该命令会在 `.\dist` 下写入 `oh-my-antigravity.exe`、`AntigravityPlus.ico`、`AntigravityPlus.lnk`，并在未指定 `--config` 且 `.\dist\config.toml` 尚不存在时生成默认配置文件，不会修改开始菜单。

完成后双击 `dist\AntigravityPlus.lnk` 即可。若后续移动了项目或输出目录，重新运行上述命令刷新快捷方式中的目标、图标与配置路径（已有的 `config.toml` 会被保留）。

### 方式三：从命令行直接启动

省略子命令时默认执行 `launch`：

```powershell
.\target\release\oh-my-antigravity.exe
# 等同于
.\target\release\oh-my-antigravity.exe launch
```

未传入 `--config` 时，`launch` 会按以下优先级自动查找配置文件：

1. 当前可执行文件同目录下的 `config.toml`（`<exe_dir>\config.toml`）
2. `%LOCALAPPDATA%\oh-my-antigravity\config.toml`
3. 若均不存在，则回退到内置默认值

### 方式四：使用自定义配置文件（`-c` / `--config`）

可以复制仓库根目录的 [config.example.toml](config.example.toml) 进行修改，再通过 `-c` 或 `--config` 指定路径：

```powershell
# 使用自定义配置直接启动
.\target\release\oh-my-antigravity.exe launch --config .\my-config.toml
# 省略 launch 子命令同样可用
.\target\release\oh-my-antigravity.exe --config .\my-config.toml

# 将快捷方式绑定到指定配置文件（校验文件存在且有效，不会在安装目录重复复制）
.\target\release\oh-my-antigravity.exe install --config D:\Configs\antigravity.toml
```

## 配置文件参考（`config.toml`）

完整带注释模板见仓库根目录的 [config.example.toml](config.example.toml)。所有配置项均为可选，未填写的字段自动采用默认值；未知字段会被严格拒绝。

### 示例配置

```toml
[antigravity]
# 可选：自定义 Antigravity.exe 路径；相对路径基于当前配置文件所在目录解析。
# 留空或省略时默认使用 %LOCALAPPDATA%\Programs\antigravity\Antigravity.exe。
# exe = 'D:\Apps\Antigravity\Antigravity.exe'

[proxy]
# 是否启用代理注入与校验；设为 false 时不传入代理参数、不修改代理环境变量、不校验 language_server.exe。
enabled = true

# 代理地址，不允许包含空格或 @ 凭据。
server = "http://127.0.0.1:7897"

# 直连绕过列表，支持字符串数组或逗号/分号分隔的单字符串（建议保留回环地址）。
no_proxy = ["localhost", "127.0.0.1", "::1"]

# 是否注入进程级代理环境变量；设为 false 时清除继承的代理环境变量并跳过校验，仅保留 Chromium 代理参数。
inject_env = true

# 是否校验 language_server.exe 已继承代理环境变量；设为 false 时保留代理环境变量但跳过校验。
verify_env = true

# 等待 language_server.exe 校验的超时时间（毫秒）；设为 0 表示禁用校验。
verify_timeout_ms = 15000

# 预留扩展示例（后续能力可在新配置段中扩展，无需增加 CLI 参数）：
# [font]
# family = "JetBrains Mono"
```

### 配置项说明

| 配置段 | 字段 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `[antigravity]` | `exe` | 字符串（可选） | `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe` | 手动指定 `Antigravity.exe` 路径；相对路径相对于当前配置文件所在目录解析，空字符串视为未设置 |
| `[proxy]` | `enabled` | 布尔值 | `true` | 是否启用代理功能；设为 `false` 时不传 Chromium 代理参数、不修改代理环境变量、不校验后端进程 |
| `[proxy]` | `server` | 字符串 | `"http://127.0.0.1:7897"` | 代理地址；启用代理时不能为空，且不允许包含空格或 `@` 凭据 |
| `[proxy]` | `no_proxy` | 字符串数组或字符串 | `["localhost", "127.0.0.1", "::1"]` | 直连绕过列表；同时支持数组与 `,`/`;` 分隔字符串，用于生成 `NO_PROXY` 与 `--proxy-bypass-list` |
| `[proxy]` | `inject_env` | 布尔值 | `true` | 是否注入 `HTTP_PROXY`、`HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY`；设为 `false` 时清除继承的代理环境变量并跳过后端校验 |
| `[proxy]` | `verify_env` | 布尔值 | `true` | 是否核对 `language_server.exe` 的代理环境变量；设为 `false` 时保留代理环境变量并跳过校验 |
| `[proxy]` | `verify_timeout_ms` | 整数（毫秒） | `15000` | 等待 `language_server.exe` 校验的超时时间；设为 `0` 表示禁用校验 |

## 工作原理与代理范围

当 `[proxy].enabled = true`（默认）时，启动器执行以下步骤：

1. **传入 Chromium 代理参数**
   - `--proxy-server=<server>`（默认 `http://127.0.0.1:7897`）
   - `--proxy-bypass-list=<rules>`：由 `no_proxy` 自动转换生成（按 `,` / `;` 拆分去空白、将裸 IPv6 地址如 `::1` 规范为 `[::1]`，并以 `;` 拼接；默认 `localhost;127.0.0.1;[::1]`；为空时省略）
2. **处理进程级环境变量**
   - `inject_env = true`（默认）时注入：
     ```text
     HTTP_PROXY=http://127.0.0.1:7897
     HTTPS_PROXY=http://127.0.0.1:7897
     ALL_PROXY=http://127.0.0.1:7897
     NO_PROXY=localhost,127.0.0.1,::1
     ```
   - `inject_env = false` 时移除进程继承的上述 4 个代理环境变量，仅保留 Chromium 代理参数并跳过后端校验。
3. **分离控制台启动**：使用 `DETACHED_PROCESS` 与空标准流拉起 `Antigravity.exe`，避免 Electron 日志刷屏当前终端或导致快捷方式控制台窗口常驻。
4. **校验 `language_server.exe`**：当 `inject_env = true`、`verify_env = true` 且 `verify_timeout_ms > 0` 时，默认等待最多 15 秒，待同一直接子进程 `language_server.exe` 稳定运行至少 1 秒后，只读校验其进程环境块中的上述 4 个变量。校验失败时输出原因（快捷方式启动时弹窗提示）并保留已启动的应用。

当 `[proxy].enabled = false` 时，启动器会跳过代理地址校验，不传入 `--proxy-server` / `--proxy-bypass-list`，不修改任何代理环境变量，也不执行 `language_server.exe` 校验，仅以防重复启动与分离控制台方式拉起 `Antigravity.exe`。

> 环境变量校验仅确认后端进程已继承代理配置；如需确认实际模型请求是否经过代理，请查看代理客户端的连接日志。

## 命令行参考

```text
oh-my-antigravity [-c|--config <PATH>] [--dry-run]
oh-my-antigravity launch [-c|--config <PATH>] [--dry-run]
oh-my-antigravity install [-c|--config <PATH>] [--output-dir <DIRECTORY>] [--dry-run]
```

### 通用参数（适用于默认启动、`launch` 与 `install`）

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `-c, --config <PATH>` | 自动查找 / 安装目录 `config.toml` | 指定 TOML 配置文件路径。`launch` 下文件必须存在；`install` 下会校验并直接绑定到该文件的绝对路径，不复制文件 |
| `--dry-run` | 关闭 | 仅预览启动配置或安装路径，不启动应用也不写入任何文件 |

### `install` 专属参数

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--output-dir <DIRECTORY>` | 未设置 | 将启动器、图标、快捷方式（以及未指定 `--config` 时的默认 `config.toml`）输出到该目录，不修改开始菜单 |

## 更新与卸载

- **更新**：重新编译后再次执行 `install` 会覆盖更新 `oh-my-antigravity.exe`、`AntigravityPlus.ico` 与 `AntigravityPlus.lnk`，同时**保留并校验**安装目录中已存在的 `config.toml`，不会覆盖你的自定义配置。若使用自定义外部配置文件，更新时重新传入 `--config <PATH>` 即可。
- **卸载（开始菜单安装）**：删除以下路径即可：
  - `%APPDATA%\Microsoft\Windows\Start Menu\Programs\AntigravityPlus.lnk`
  - `%LOCALAPPDATA%\oh-my-antigravity\`（含 `oh-my-antigravity.exe`、`AntigravityPlus.ico` 和 `config.toml`）
- **卸载（`--output-dir` 便携输出）**：直接删除对应输出目录中的相关文件或整个目录即可。

## 开发与验证

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run -- launch --dry-run
cargo run -- install --dry-run
```

- `cargo test --locked` 会运行配置解析、CLI、安装逻辑单元测试，以及 [tests/process_tree.rs](tests/process_tree.rs) 端到端集成测试，使用独立模拟进程覆盖配置文件驱动的重复启动拦截、`--proxy-bypass-list` 透传、标准输出分离、子进程环境变量继承、缺失变量检测、`inject_env = false`、`proxy.enabled = false` 以及缺失配置与未知字段报错。
- 两条 `--dry-run` 命令默认检查本机已安装的 Antigravity；也可配合 `--config <PATH>` 验证自定义配置。
