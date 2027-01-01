# Xfast

Xfast 是用 Rust 构建的开发项目提速工具箱：单文件、离线、跨平台。决策树/规则链模型，不是 LLM。

> **当前版本：`v0.8.0-alpha.0`（预发布，`capacity: contract-preview`）**
> 本仓库对应此候选版本的源码、冻结契约与公开设计文档；仅发布 `v0.8.0-alpha.0`，后续版本尚未发布。

## 当前能力（alpha.0）

| 能力 | 状态 |
|---|---|
| `--version` / `version` / `-V`、`--help` | 可用 |
| `licenses` | 离线打印 6 份声明（5 份 MIT 全文 + PSF 占位），共 186 行 |
| `analyze <path>` | 支持 `--facts`、`--extract`、目录内 `facts.tsv`；`--format yaml\|json`、`--fail-on <level>`、`--contract <path>`；同输入输出逐字节确定 |
| 无事实输入 | 退出码 5，stderr 输出 `E-CLI-UNAVAILABLE`，stdout 仍输出合法 C-1 报告（`findings: []`） |
| 安全修复 | facts 路径越界/绝对路径/符号链接逃逸拒绝；契约 JSON 深度与大小上限；重复键拒绝；YAML 控制字符转义 |

已知限制：

- 无 `.xfd` 模型载荷，`model.id` 为规则链描述符（`xfd-rulechain-0.8.0`，72 nodes）或骨架描述符（`xfd-skeleton-0.8.0`，1 node）。
- 无运行时度量：`budgets: []`、`metrics: {}`、`measurement: degraded`。
- `--extract` 仅为启发式局部抽取，不得用于门禁。
- 不写文件：无 `apply` / `verify` / `--write` / ledger 落盘。
- 单线程；`run.stacks` 固定 `["react"]`（骨架为空）；无 agent-protocol / Router。

## 构建与测试

要求 Rust stable（edition 2021，零第三方 crate）：

```bash
cargo build --release --locked
cargo test --locked
```

规格断言脚本（需要 `jq`）：

```bash
BIN=target/release/xfast bash verify.sh
```

## 目录结构

| 路径 | 说明 |
|---|---|
| `src/`、`tests/`、`fixtures/` | Rust 实现、测试与 6 个 React 夹具 |
| `spec/` | 冻结契约与规范（C-1~C-7 等）及校验工具/示例 |
| `design/` | 公开设计与计划文档 |
| `verify.sh` | 6 个夹具的规格断言（113 条） |
| `LICENSE` | 自有代码 Apache-2.0 |
| `THIRD-PARTY-NOTICES.md`、`licenses/` | 内置语料的第三方许可声明 |

## 发布产物

Release 页 `v0.8.0-alpha.0`（pre-release）附 r4 候选包产物与 `SHA256SUMS`：

- Linux x86_64 单文件（静态 musl + UPX）
- Windows x86_64 exe 与 zip（备用未压缩 exe）
- SBOM（CycloneDX 1.5）、`README.md`、`RELEASE.md`、`ERRATA-C1-1.0.1.md`、许可与第三方声明

下载后离线校验：

```bash
sha256sum -c SHA256SUMS
```

本轮无 macOS 预构建产物；原生 macOS / Windows 构建与测试结果以 GitHub Actions 为准。

## 安全与状态说明

- 当前对外口径为 `v0.8.0-alpha.0` 预发布候选；未发布后续版本。
- 已合入安全审计要求的路径穿越、契约 JSON 上限/重复键、YAML 控制字符与契约优先级修复。
- 仍未关闭：二进制加固与代码签名、macOS 原生构建/签名、原生 Windows 实机验证；公开仓库与 CI 证据待安全审计复验。
- 冻结语料许可占位文本中引用的历史版本字样为语料原文，按原样保留。
