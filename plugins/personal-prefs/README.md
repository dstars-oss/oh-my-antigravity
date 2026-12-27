# personal-prefs

个人通用偏好插件，包含跨对话常驻生效的沟通与表达规则（`rules/AGENTS.md`）。

## 包含内容

- `rules/AGENTS.md`：日常问答与协作中的表达准则（翻译底层工具标识符、保留关键专有名词、扫读优先的结构化排版，以及代码排障场景的边界）。

## 启用与同步

通过仓库 CLI 部署到本机：

```powershell
.\cli\target\release\oh-my-antigravity.exe deploy --name personal-prefs
```

在其他 PC 上同步：拉取仓库最新提交后执行 `oh-my-antigravity deploy`（或使用 `--mode link` 创建目录联接，后续 `git pull` 自动热生效）。
