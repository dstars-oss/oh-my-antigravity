# oh-my-antigravity

Windows 上的 Antigravity 独立代理启动器。通过 **AntigravityPlus** 快捷方式或命令行启动 Antigravity，让本次启动的应用及支持代理环境变量的子进程（如 `language_server.exe`）走指定本地代理，而**不修改** Windows 系统代理、用户环境变量或 Antigravity 安装文件。原有的 Antigravity 快捷方式照常使用。

## 特性

- **进程级代理隔离**：仅为本次启动的 `Antigravity.exe` 注入 Chromium 代理参数与进程环境变量，退出即失效。
- **独立入口与原生图标**：从本机 `Antigravity.exe` 提取原始多尺寸图标，生成独立的 `AntigravityPlus.lnk` 快捷方式。
- **防重复启动**：若当前 Windows 会话已有 `Antigravity.exe` 运行，拒绝重复拉起并提示先完全退出，避免复用旧进程导致代理未生效。
- **无残留控制台**：以分离模式启动 `Antigravity.exe` 并断开标准输入/输出继承；校验完成后启动器自动退出，控制台窗口随之关闭。
- **后端环境校验**：启动后只读核对直接子进程 `language_server.exe` 是否继承了预期的代理环境变量，不记录无关环境变量内容。

## 环境要求

- 64 位 Windows
- 已安装 Antigravity（默认路径 `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe`）
- 已安装 Rust MSVC 工具链与 Visual Studio C++ 构建工具
- 本地代理服务正在监听（默认 `http://127.0.0.1:7897`）

## 快速开始

### 方式一：安装到开始菜单（推荐）

在项目根目录打开 PowerShell，编译并安装：

```powershell
cargo build --release --locked
.\target\release\oh-my-antigravity.exe install
```

确认代理已在 `127.0.0.1:7897` 监听，**完全退出**已打开的 Antigravity，然后从开始菜单启动 **AntigravityPlus**。

### 方式二：输出到便携目录（不写入开始菜单）

如果希望把启动器、图标和快捷方式集中放在指定目录（例如 `.\dist`）：

```powershell
cargo run --release --locked -- install --output-dir .\dist
```

完成后双击 `dist\AntigravityPlus.lnk` 即可。若后续移动了项目或输出目录，重新运行上述命令刷新快捷方式中的目标与图标路径。

### 方式三：从命令行直接启动

省略子命令时默认执行 `launch`：

```powershell
.\target\release\oh-my-antigravity.exe
# 等同于
.\target\release\oh-my-antigravity.exe launch
```

### 自定义代理或安装路径

安装时指定的 `--proxy`、`--no-proxy`、`--antigravity-exe` 会自动写入快捷方式参数（代理地址不支持空格及内嵌账号密码）：

```powershell
.\target\release\oh-my-antigravity.exe install `
  --proxy http://127.0.0.1:7890 `
  --no-proxy "localhost,127.0.0.1,::1,.internal" `
  --antigravity-exe "D:\Apps\Antigravity\Antigravity.exe"
```

## 工作原理与代理范围

启动 `Antigravity.exe` 时，启动器会：

1. **传入 Chromium 代理参数**
   - `--proxy-server=<proxy>`（默认 `http://127.0.0.1:7897`）
   - `--proxy-bypass-list=<rules>`：由 `--no-proxy` 自动转换生成（按 `,` / `;` 拆分去空白、将裸 IPv6 地址如 `::1` 规范为 `[::1]`，并以 `;` 拼接；默认 `localhost;127.0.0.1;[::1]`；为空时省略）
2. **设置进程级环境变量**
   ```text
   HTTP_PROXY=http://127.0.0.1:7897
   HTTPS_PROXY=http://127.0.0.1:7897
   ALL_PROXY=http://127.0.0.1:7897
   NO_PROXY=localhost,127.0.0.1,::1
   ```
3. **分离控制台启动**：使用 `DETACHED_PROCESS` 与空标准流拉起 `Antigravity.exe`，避免 Electron 日志刷屏当前终端或导致快捷方式控制台窗口常驻。
4. **校验 `language_server.exe`**：默认等待最多 15 秒，待同一直接子进程 `language_server.exe` 稳定运行至少 1 秒后，只读校验其进程环境块中的上述 4 个变量。校验失败时输出原因（快捷方式启动时弹窗提示）并保留已启动的应用。

> 环境变量校验仅确认后端进程已继承代理配置；如需确认实际模型请求是否经过代理，请查看代理客户端的连接日志。

## 命令行参考

### 通用参数（适用于 `launch` 与 `install`）

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--proxy <URL>` | `http://127.0.0.1:7897` | 代理地址，不允许包含空格或 `@` 凭据 |
| `--no-proxy <列表>` | `localhost,127.0.0.1,::1` | 直连绕过列表，同时写入 `NO_PROXY` 与 `--proxy-bypass-list`（建议保留回环地址） |
| `--antigravity-exe <PATH>` | `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe` | 手动指定 `Antigravity.exe` 路径 |
| `--dry-run` | 关闭 | 仅预览启动参数或安装路径，不启动应用也不写文件 |

### `launch` 专属参数

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--no-env` | 关闭 | 清除继承的 4 个代理环境变量，仅传入 Chromium 代理参数 |
| `--no-env-check` | 关闭 | 保留代理环境变量，跳过 `language_server.exe` 校验 |
| `--env-check-timeout-ms <MS>` | `15000` | 等待 `language_server.exe` 的超时时间（毫秒）；设为 `0` 表示禁用校验 |

### `install` 专属参数

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--output-dir <DIRECTORY>` | 未设置 | 将可执行文件、图标与快捷方式全部输出到该目录，不修改开始菜单 |

## 更新与卸载

- **更新**：重新编译后再次执行 `install`（如有自定义参数需重新传入），会覆盖更新启动器、图标与快捷方式。
- **卸载（开始菜单安装）**：删除以下路径即可：
  - `%APPDATA%\Microsoft\Windows\Start Menu\Programs\AntigravityPlus.lnk`
  - `%LOCALAPPDATA%\oh-my-antigravity\`（含 `oh-my-antigravity.exe` 和 `AntigravityPlus.ico`）
- **卸载（`--output-dir` 便携输出）**：直接删除对应输出目录中的 3 个文件或整个目录即可。

## 开发与验证

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run -- launch --dry-run
cargo run -- install --dry-run
```

- `cargo test --locked` 会运行单元测试以及 [tests/process_tree.rs](tests/process_tree.rs) 集成测试，使用独立模拟进程覆盖重复启动拦截、`--proxy-bypass-list` 透传、标准输出分离、子进程环境变量继承、缺失变量检测与 `--no-env` 清除行为。
- 两条 `--dry-run` 命令需要本机已安装 Antigravity。
