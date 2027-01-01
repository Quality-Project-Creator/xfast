# C-5 项目契约（project-contract）v1.0.0-draft.2

> **状态**：draft（**未冻结**），随 CR-010 评审。签定后才能作为 beta.1 的硬输入。
> **修订记录**：`2027-01-01 draft.2` —— 同步安全修复后的实际查找顺序（`contract.rs` 注释「安全审计 P2，不得反转」），登记 `E-C5-10` 与重复键归 `E-C5-07`；`schema_version` 仍为 `"1.0"`，字段语义零变化。不触及 C-1–C-4，不涉及 CR-012 代签。
> **机读定义**：`spec/project-contract.schema.json`（唯一权威）。本文件只解释**语义**与 schema 表达不了的规则。
> **一句话**：没有契约，工具不扫描、不推断、不优化——直接拒绝。

---

## 1. 读取顺序（硬约束）

契约查找优先级（与实现 `src/contract.rs` `load()` 一致；`target` = CLI 目标目录参数 `args.target`）：

```
--contract <path>  >  XFAST_CONTRACT 环境变量  >  <target>/xfast.project.json  >  ./xfast.project.json（cwd）
```

```
0. locate
   - 给出 --contract：只读该路径；不存在 → exit 66（E-C5-09），不可读 → exit 64（E-C5-07），**不回退**
   - 否则设了 XFAST_CONTRACT：只读该环境变量指向的路径；不存在 → exit 66，不可读 → exit 64，**不回退**
   - 都未给出：依次探测 <target>/xfast.project.json 与 ./xfast.project.json（cwd），取第一个存在的常规文件
   - 后两处都不存在：当前实现放行进入无契约运行（见下方「与实现的差异 D-2」）
1. 读取 + JSON 解析（安全上限：字节 ≤ 1,048,576 B（1 MiB）、嵌套深度 ≤ 64、重复键拒绝）
   - 超大小 / 超深度上限 → exit 5，输出 E-C5-10（stdout 为空）
   - 重复键 / 语法错误 / 非 UTF-8 或读取失败 → exit 64，输出 E-C5-07
2. 最小 schema 校验（root 为 object、仅 9 个已知顶层键、必填键与类型、枚举值）  失败 → exit 64，输出 E-C5-07
3. 契约版本闸：schema_version=="1.0"   否则 exit 65（E-C5-08，不做兼容猜测）
4. VR1–VR7 语义校验（目标设计；当前实现未实现，见「与实现的差异 D-1」）  失败 → exit 64
5. 冻结只读快照（指纹 sha256），后续阶段只读快照，不二次读盘
6. 进入 inventory 扫描
```

**安全约束（不可反转）**：显式 `--contract` 与 `XFAST_CONTRACT` 一旦给出就必须生效，缺失即失败、绝不回退到目标目录或 cwd。防止不可信项目目录在 cwd 或目标路径放置同名契约文件劫持显式指定的契约（安全审计 P2 修复动机）。

**禁止行为**：`schema_version` 不匹配时「尽力解析」；以 `scale_hint` 替代实际扫描；契约解析超限后截断或降级继续。

### 与当前实现的差异（如实登记，供 QA/核心对齐，不代表已实现）

| # | draft 目标设计 | 当前实现（`xfast-impl-alpha` / `build-r4`，`contract.rs`） |
|---|---|---|
| D-1 | VR1–VR7 语义校验失败 exit 64（`E-C5-01…06`） | **未实现 VR1–VR7**（源码头注释明示）；当前只执行第 2 步最小 schema 校验 |
| D-2 | 契约缺失不得用默认值继续 | 无 `--contract`、无 `XFAST_CONTRACT` 且目标目录与 cwd 均无 `xfast.project.json` 时，`load()` 返回 `Ok(())`（无契约继续，不报 66）；显式/环境变量路径缺失则报 `E-C5-09` exit 66 |

---

## 2. 各段语义

### 2.1 `project`

| 字段 | 语义 | 注意 |
|---|---|---|
| `id` | 稳定标识，用于产物命名与基线归档 | 变更即视为不同项目，基线不继承 |
| `root` | 项目根 | 必须真实存在；`..` 逃逸直接拒（VR2） |
| `language` | 主语言 | `mixed` 时规则集取并集，`monorepo` 由 Q-06 另行处理 |
| `vcs` | `git` 时允许用 commit 作为基线锚点；`none` 时基线只能用时间戳 | — |
| `scale_hint` | 仅调度初值 | **不得**据此跳过扫描或直接定档 |

### 2.2 `commands`

- `build` / `test` **必填**：它们是「优化是否可信」的唯一证据来源。
- `expect_exit` 支持整数或数组：`pytest` 无测试时返回 5，属正常，需 `[0,5]`。
- `timeout_s` 缺省 600，硬上限 3600；超时记为 `E-CMD-TIMEOUT`，该阶段结论标 `unverified`。
- `env` 最多 64 项，仅追加不覆盖父进程（避免把 CI 变量意外改掉）。

### 2.3 `entrypoints`

- `kind` 决定探针：`cli`→执行+退出码；`http`→起服务+健康检查；`lib`→仅符号存在性；`worker`→起停+一次空转；`bench`→按 bench 口径。
- `hot=true` 只提升优化候选优先级，**不改变任何规则判定**（否则 golden 会漂移）。
- `probe.timeout_s` 缺省 30；探针失败不阻断分析，只使该入口相关 patch 标 `unsafe`。

### 2.4 `bench`

- 有 `bench` 段 → 性能声明必须引用 `metric`；无 → **禁止声称性能改进**（可报结构性发现与静态估算，须标 `estimated=true`）。
- `samples ≥ 3`（建议 7）、`warmup ≥ 0`，统计用中位数 + MAD，禁用均值（抗离群）。
- `regression_budget_pct` 默认 5：改后劣化超过它即判 `unsafe`，即使功能测试全绿。

### 2.5 `scope`

| 字段 | 默认 | 语义 |
|---|---|---|
| `allowed_paths` | 空=全仓（受禁区约束） | glob，`**` 跨目录 |
| `forbidden_paths` | **必填非空** | 优先级高于 `allowed_paths`；命中即丢弃 patch，记 `blocked_by_scope` |
| `max_files_changed` | 不限 | 超出则按 impact 降序截断，并标 `truncated=true` |
| `max_diff_lines` | 不限 | 同上 |
| `allow_dependency_change` | `false` | 为 false 时锁文件变更即 `unsafe` |
| `allow_public_api_change` | `false` | 为 false 时导出符号变化即 `unsafe` |
| `allow_test_edit` | `false` | 为 false 时改动测试文件即 `unsafe`——**改测试后「通过」不再是证据** |

### 2.6 `constraints`

- `budget_wall_s`：整个 pipeline 的硬墙（默认 600，上限 7200）。触墙 → 立即收敛输出 `partial=true`。
- `max_tier`：用户降档权，工具只能取 `min(自动定档, max_tier)`。
- `network`：`deny` 时任何联网命令记 `E-C5-NET` 并使相关结论 `unverified`。
- `workers`：上限，实际取 `min(workers, cpu_cores, 4)`，被夹紧时输出 `clamped=true`。

### 2.7 `baseline`

存在时：改进声明必须相对 `baseline.metrics`；不存在时：只能报「相对本次测量（不可比）」。**禁止跨项目借用基线。**

---

## 3. 规则 VR1–VR7

| ID | 规则 | 失败码 | 级别 |
|---|---|---|---|
| VR1 | `allowed_paths` 与 `forbidden_paths` 无字面/前缀重叠 | E-C5-01 | 拒绝 |
| VR2 | `root` 存在、是目录、解析后无 `..` 逃逸 | E-C5-02 | 拒绝 |
| VR3 | `commands.*.cwd` 落在 `root` 内 | E-C5-03 | 拒绝 |
| VR4 | `entrypoints[].path` 存在（`kind=lib` 时允许缺失，由 probe 决定） | E-C5-04 | 拒绝 |
| VR5 | 有 `bench.metric` 则须有 `commands.bench` 或可复现 `bench.dataset` | E-C5-05 | 拒绝 |
| VR6 | `workers > cpu_cores` → 夹紧并 `clamped=true` | W-C5-01 | 警告 |
| VR7 | 合规目录（`spec/**`、`licenses/**`、`.github/**`）命中 `forbidden_paths` 时不得被删除 | E-C5-06 | 拒绝 |

---

## 4. 错误码

| 码 | 含义 | 退出码 |
|---|---|---|
| E-C5-01…06 | VR 校验失败 | 64 |
| E-C5-07 | JSON 语法错误 / **重复键**（同层同名键一律拒绝，不取后者覆盖）/ 文件不可读（非 NotFound）/ 最小 schema 校验失败 | 64 |
| E-C5-08 | `schema_version` 不匹配 | 65 |
| E-C5-09 | 契约文件找不到（当前仅对 `--contract`、`XFAST_CONTRACT` 指定路径及已探测存在但读取失败的场景触发；隐式全未命中见 D-2） | 66 |
| E-C5-10 | **解析器输入上限超限**：契约字节数 > 1,048,576 B（1 MiB）或 JSON 嵌套深度 > 64 层 | **5**（v1.0 §4.6「关键能力不可用且未被允许降级」；stdout 为空，stderr 打 `E-C5-10`） |
| E-CMD-TIMEOUT | 命令超时 | 非致命（该阶段 `unverified`） |
| E-C5-NET | `network=deny` 却发生联网 | 非致命（该结论 `unverified`） |

退出码说明：`E-C5-10` 复用 v1.0 §4.6 既有码 **`5`**（关键能力不可用且未被允许降级），**不占用 64–66**；`64/65/66` 为 C-5 契约闸专用码（sysexits 习惯，与 C-1 的契约错误码约定一致）。注意 v1.0 §4.6 原表只列 0–5，64–66 属契约扩展码，引用时以本表为准。

---

## 5. 示例

见 `spec/examples/project-contract/`：

| 文件 | 期望 |
|---|---|
| `valid/min.json` | PASS（仅必填 + scope 禁区） |
| `valid/full.json` | PASS（含 bench/baseline/constraints） |
| `invalid/no-forbidden.json` | FAIL：`'forbidden_paths' is a required property`（已实测） |

复跑：

```bash
python3 - <<'PY'
import json,glob
from jsonschema import Draft202012Validator
v=Draft202012Validator(json.load(open('spec/project-contract.schema.json')))
for f in sorted(glob.glob('spec/examples/project-contract/*/*.json')):
    e=list(v.iter_errors(json.load(open(f))))
    print(f.split('/')[-2], f.split('/')[-1], 'PASS' if not e else 'FAIL:'+e[0].message[:60])
PY
```

期望输出：`invalid no-forbidden.json FAIL:...`、`valid full.json PASS`、`valid min.json PASS`。

---

## 6. 待签字项

| 项 | 决策人 | 默认 |
|---|---|---|
| `forbidden_paths` 必填非空 | 产品 | 采纳，不许放宽 |
| `allow_test_edit` 默认 false | 测试 | 采纳 |
| 退出码 64–66 段位 | Rust 核心 | 采纳（不与 0/1/2 冲突） |
| 是否支持 monorepo 多契约 | 架构师 | beta.1 不支持（Q-06） |
