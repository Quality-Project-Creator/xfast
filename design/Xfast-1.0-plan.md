# Xfast 1.0 产品与架构合并计划（Single Plan）

| 项 | 值 |
|---|---|
| 文档性质 | 产品范围 / 优先级 / 验收 / 命名 与 技术架构的**合成定稿候选**（合并并裁决后取代两份平行计划作为统一评审基线；原两份文件保留作历史记录，不删改） |
| 输入件 | 产品计划 `design/Xfast-1.0-product-plan.md`（sha256 前缀 `cc6e2d6c3c3a`）+ 架构计划 `design/Xfast-1.0-architecture.md`（sha256 前缀 `3396130bf608`） |
| 复核回执 | 已逐条落实架构 Conditional PASS 复核 `design/Xfast-1.0-plan-review.md` 的 M-1…M-15，并并入其 §2.1–§2.5 的 T-A1…T-A5 技术终稿（见 §0.5 A、正文修订点与附录 E） |
| 状态 | Merged Draft v1.1 —— 架构复核回执已套用（产品 D-01…D-16 方向不变）；仍待 Rust 核心、模型、测试、构建发布、安全审计等会签；所有契约/门禁/退出码/CLI 旗标变更均为提案，须走 CR 后生效 |
| 正式代号与 CLI | 一键工作流英文代号：**`Interlock`**；一键 CLI 动词：**`xfast optimize`**；回滚：**`xfast rollback`**（不再使用架构稿中的占位代号，也不选用 `xfast run`） |
| 冻结纪律 | 本文件不修改 0.8 签字设计（`Xfast-v0.8.0-beta-design.md` sha256 `329b92474c5e38c6…`）、C-1–C-4 冻结契约与 QG1–QG7 判据；全文不写实现代码 |
| 版本消歧 | “0.8 设计 v1.0”指已签字冻结的设计**文档版本**；“Xfast 1.0”指本文规划的未来**产品版本**。对外禁止简写“v1.0 已签字”造成歧义 |

---

## 0. 一页执行摘要与决策总览

### 0.1 一页执行摘要

- **产品定位**：Xfast 1.0 是**离线、单文件、契约驱动、可回滚的开发优化工具箱**。三条主线——**速度（Speed）**、**系统资源占用（Resource）**、**安全（Security）**——共享同一套 C-5 契约、只读事实层（`facts-v1`）、自研决策森林（**非 LLM**）与 G1–G6 验证闸门。治理对象是**开发项目与开发生命周期**（源码、依赖锁文件、构建/测试/dev 配置、容器/CI 配置）及其运行时资源行为；不是电脑管家、系统清理器或杀毒软件。
- **模型角色**：自研决策森林仍是适配与排序核心（L1 路由、L2 各域判别、L3/策略排序与封闭模板 ID 选择，输出 `decision_path`）；Interlock **不是第四个“大模型”**，而是由确定性代码执行的硬策略状态机。`keep`/`revert`、回滚、落盘与门禁裁决永不交给模型拍板（模型无法推翻测试红或回归超预算）。若三域编排模型训练数据不足，0.9 RC 可由模型负责人举证后切换为**确定性规则策略表承担编排**，不硬凑训练数据。
- **一键承诺的诚实口径**：**`Interlock` = 一键启动一条联锁保护流水线，不是一键免检放行。** 默认 `xfast optimize` 是**只读 dry-run 计划**；落盘必须显式 `--write` 且同时给 `--revert-on-fail`（缺一退出码 2），无 `--yes`/`--force` 绕过。“把所有优化都做好”指在契约 `scope`、档位、离线规则/已授权适配器与 `budget_wall_s` 内，把所有已发现、无冲突、可验证且过 G 门的优化闭环做完；其余全部显式归入四张清单交底，绝不把“未做/未验证”写成“已完成”。
- **聚合策略**：采用架构**四轨聚合**（内置表驱动 / 报告导入 `report_import` / BYO 本机工具 / 官方签名可选包），产品侧定优先级与配额：**导入产物与内置规则优先，BYO 受控接入其次，官方签名分发第三方二进制最克制**。单一写者原则不变——外部工具永不直接在真实工作区改写源码（`--fix` 仅在 Shadow Tree 影子副本跑后回收 diff 再过 Xfast 闸门）。1.0 **不扩新编程语言代码级 L2 栈**。
- **当前真实起点（不假设 beta.0 已发）**：截至 2027-01-01，对外**零已发布版本**；`v0.8.0-alpha.0`（r4）为 `NOT RELEASED / HOLD`。需区分两个本地快照：`dist-hold/` 首屏记录版 `analyze` 退出码 5、12 规则 0 接线；alpha r4 实现（`xfast-impl-alpha` / `dist/`）已含 12 条 React 规则启发式链（72 标注节点，非完整 `.xfd` 三层森林）与 `--extract` 部分事实（45 键中 26 键），仍**无 `apply`/`verify`**，P1-03（无公开仓库/CI/离线签名）安全审计项 OPEN 阻断公开发布。C-5 仍为 draft（D-1 VR1–VR7 未实现、D-2 隐式无契约放行）；CR-012 缺核心联署与用户追签；CR-010 B1/B2 未会签；原生 Windows、macOS 与 2C4G SATA 参考真机均 BLOCKED。路线严格 **0.8.x 收尾 → 0.9 过渡 → 1.0 GA**，不设日期，不跳版。

### 0.2 版本路线总表（无具体日期）

| 阶段 | 主题 | 入口条件 | 核心范围（与留后边界） | 退出标准（摘要，详表见 §3） | 当前基线状态（2027-01-01） |
|---|---|---|---|---|---|
| 阶段 0（现在可并行，非发布） | 合并计划评审与 CR/语料准备 | 本合并稿评审（设计线不受 alpha HOLD 阻塞） | 冻结 In/Out、C-5 draft 修订方向、C-8/C-9/C-10 提案编号申请、安全/资源语料锁定 commit 与许可 | 产品与架构会签本稿；§0.5 未决项中的设计类问题有书面结论；CR 草案登记（不动冻结件字节） | 可立即推进 |
| **0.8.x 收尾**（含必要的 0.8 预发布迭代） | 把速度优化闭环与契约/安全债还清 | 当前 HOLD 起点；alpha.0 处置二选一留痕（达标解除 HOLD，或正式终止记墓碑转后续版本线） | `.xfd` 三层模型与规则接线（或如实按规则链标注）、`apply`/`verify` + 字节备份回滚、VR1–VR7（闭 D-1）、C-5 B3 冻结、CR-012 双签与 §4.5 键规则澄清、B1/B2 会签、P1-03 关闭（公开来源 + 离线签名载体） | E-08-1…E-08-6 全 PASS：冻结哈希一致、QG1–7 全绿（recall≥0.90 / precision≥0.95 / gate≥60% / 误改≤2%）、故障注入回滚一致、8 MiB / 250 ms / 180 MB / 60 s 参考机实测、安全审计 **P0=0 且 P1=0**、原生 Linux + 原生 Windows 通过（macOS 未测则显式标 BLOCKED 不作已认证宣传） | 全部未达成：alpha HOLD、无 apply/verify、VR 未实现、P1-03 OPEN、CR-012 未双签；2C4G 参考机与原生 Win/mac BLOCKED |
| **0.9 过渡**（0.9.0 骨架 → 0.9.x 受控写入） | 三域只读先落地，工作流与外部协议压力测试 | 0.8.x 退出标准全 PASS（0.9 设计/CR 准备可提前并行，代码主线实现须等 0.8.x 收口）；外部适配安全预审完成 | 速度稳定 + 资源 5 类测量器与只读规则 + 安全首批静态规则与脱敏；完整 Interlock 状态机与回滚；C-8/C-9 在 0.9 RC 前冻结；BYO + 报告导入；**0.9.0 Interlock 只开 dry-run，`--write` 仅限内置白名单且须 QG13 全绿后开启**；0.9 官方签名可选包目标 2 个（外部进程工具去重合计 ≤3 种） | E-09-1…E-09-6 全 PASS：新契约/字段 golden 零漂移、QG1–7 绿且已会签 QG8–11 与 **QG12–14 转阻断全绿**、确定性计划字节一致、子进程/秘密/env 隔离与退出零残留、原生平台核验或标 BLOCKED 禁写、写功能开启前安全审计 **P0=0 且 P1=0** | 未开始（阻塞于 0.8.x 与 CR 会签） |
| **1.0 GA**（`1.0.0-rc.*` 候选 → GA，RC 期功能冻结） | 三线可信闭环 + Interlock 正式可用 + 精选四轨工具聚合 | 0.9 退出标准全达成并经测试独立复验；C-8/C-9/C-10 等全部契约 frozen 路径明确；1.0 范围表签字冻结；参考机与目标原生 runner 就位或有书面缩减矩阵 | 三主线按能力地图交付（安全模板若未过闸允许只读交付并写明）；Interlock 全量默认 dry-run + 白名单写入；官方签名可选包**承诺基线 3 个、发布目标 4 个、硬上限 5 个**（BYO/导入分列计数） | E-10-1…E-10-8 + §4 可测门禁指标全达标：全 frozen 契约、所有生效门连续 3 次全量全绿、三主线有实测闭环证据或如实只读、≥20 混沌场景回滚与 dry-run 零变动达标、8 MiB/28 MiB 等预算实测不破、原生平台认证矩阵一致、独立安全审计 **P0=0 且 P1=0**（含全部官方包与供应链） | 未开始；2C4G SATA 参考机、原生 Win/mac、公开签名供应链未就位 |

> 路线硬规则：1.0 设计准备线与 0.8 收尾可并行，**0.9 代码主线实现不得越过 0.8.x 退出标准强行开工**。任一门禁未过，合法出路只有两条：延后该阶段，或按规则缩减当版能力/平台范围并在 RELEASE/官网显著标注（保持 alpha/beta/RC 真实标签）；绝不降阈值、删 fixture 或把 Wine/沙箱结果冒充原生/2C4G 认证。

### 0.3 关键决策表（含 P-1…P-5 产品裁决摘要）

完整裁决理由见 **附录 A**；标 `[CR]` 的项须走 CR 或会签后才生效。

| 编号 | 决策点 | 最终产品裁决 | 一句话理由 / 关键边界 |
|---|---|---|---|
| D-01 | P-1：是否默认 dry-run | **是，默认 dry-run**。`xfast optimize` 不带 `--write` 只做 `contract → scan → plan → report`，**默认不启动外部 build/test/bench 进程**（纯静态计划、逐字节确定、目标目录 0 变动含不留 `.xfast`）。显式基线测量旗标定为 **`--measure-baseline`**（走 CLI CR），开启后缓存/临时文件全部重定向到 run_tmp 隔离目录：`run_tmp` 默认建在目标根目录之外的系统私有临时目录（`0700`），也可由用户 `--state-dir` 显式指向非目标路径，**绝不在目标目录内创建临时目录以免改变父目录 mtime**（架构复核可行） | 既守 ADR-012 红线与 QG13 严格 dry-run（连父目录 mtime 也不变），也消除“dry-run 跑测试弄脏缓存/超时”的用户意外 |
| D-02 | P-1：双钥匙与写入边界 | 落盘必须同时 `--write --revert-on-fail`，缺一 exit 2；**不提供单旗标别名，禁止 `--yes`/`--force` 绕过**。契约 `scope`/`forbidden_paths`/`allow_*`/VR7 是写边界上限，CLI 不能越过契约放宽 `[CR]` | 双旗标语义直白；用户想改依赖/测试必须改契约重新确认，不靠命令行临时破例 |
| D-03 | 正式英文代号 | **`Interlock`**（联锁），替换全部占位代号；作功能代号与文档品牌，不作独立二进制名或商标 | 体现“每步满足条件才解锁、异常即保持回滚”，避开营销滥词与工作流引擎重名 |
| D-04 | CLI 动词（`run` vs `optimize`） | 选 **`xfast optimize`**；回滚固定 **`xfast rollback`**；既有 `analyze/plan/apply/verify` 四动词语义不动；本地包管理用 `xfast pack`（`install` 仅本地文件、安装≠启用） | `run` 像 npm/cargo run 易误读为“运行项目”，`optimize` 自解释；不扩 C-1 `run.mode` 枚举，mode 映射已定稿：dry-run 固定 `plan`、写入态固定 `apply`（见 §2.1，CLI/CR 登记即可） `[CR]` |
| D-05 | P-2：四轨聚合与官方可选包数量 | 采纳**四轨制**。官方签名可选包 0.9 目标 2 个；1.0 GA **承诺基线 3 个、发布目标 4 个、硬上限 5 个**；坚持**一工具一包**。外部进程工具（BYO + 官方包工具按 `tool.name` 去重）0.9 ≤3 种、1.0 GA ≤8 种。**两条优先约束**：① 官方包数量承诺服从 D-11 安全剔除优先级——任一包因未闭合 P1 被剔除时，当版承诺/披露数以实际通过审计数为准并在 RELEASE 写明（按缩减范围处理），绝不放宽 P1=0；② ≤3 / ≤8 仅计正式支持矩阵条目，超配额的 BYO 条目只能标 `experimental` 单列（同样受启用授权与安全门约束）或不列入当版 | 官方再分发二进制的许可/跨平台编译/安全审计成本最高，宁少勿滥；安全剔除永远优先于凑包数量与凑适配数量 |
| D-06 | P-2：对外计数口径 | **不设混合的“支持工具总数”头条数字**，分三行披露：① 官方签名可选包 N 个；② 本机 BYO 适配 M 个；③ 导入格式 K 种。附四级自动化标签（`import-only`/`read-scan`/`plan-only`/`verified-auto`）各自规则条数。SARIF 按格式计 1 种，不按产出工具数放大；导入报告中的第三方工具只有逐工具完成导入 fixture 与映射三件套才可列名“报告来源兼容示例”，不计入前两行。支持生态按跑通黄金 fixture 的栈/项目结构计，Monorepo 不另算生态 | 杜绝把“能读 SARIF”吹成“支持 50 个扫描器”；“框架能接很多工具”与“官方维护多少工具”彻底分开 |
| D-07 | P-2：生态顺序与离线漏洞公告库定位 | 生态顺序：**Node/Web → Python → Rust/Go 仅限配置与工具链事实/导入报告（不进 1.0 代码级 L2 新栈）**。离线公告库**匹配机制与快照日期/stale 展示为 1.0 必交付能力**；首发基线条目数按实测公布，不承诺覆盖量或实时性。若 GA 前公告运营/许可未达标，降级为“静态规则 + 报告导入”主打，内置公告匹配标 `experimental` 撤下主卖点 | 既兑现 SEC-2 离线核查，又不把不可控的漏洞情报运营变成 GA 硬伤（对齐架构 R-8） |
| D-08 | P-3：资源阈值是否作为承诺 | **承诺“阈值规则本身”（超过就 revert、未达效应阈值就不宣称收益），不承诺每个项目能省多少资源**。非回归上限（超即 revert）：墙钟/bench 与 CPU 时间相对劣化 >5%（沿用 `regression_budget_pct`，**不加噪声带豁免放松**）；峰值 RSS 增幅 > `max(基线5%, 16 MiB)`；启动 > `max(基线5%, 50 ms)`；目录字节膨胀 >5%（IO 可测时 >5%，不可测 `unknown`）；后台进程非声明增加 >0（Xfast 自身 =0 硬门）。宣称改进须 `measured` + 降幅 > `2×MAD` + 最小效应（CPU≥3%、RSS≥5% 且≥16 MiB、目录≥5% 且≥64 KiB、启动≥10% 且≥50 ms、wall 超噪声带）。规则冻结后只严不松；Windows/macOS 未原生验证测量能力标 `unknown` 不硬承诺 | 统一了架构 §4.3.2 与 P-3 中“max 公式”与“且超噪声带”的文字歧义：revert 门从紧不加豁免条件，`2×MAD` 只用于判定“有效改进”，防止高方差样本放宽回归 |
| D-09 | P-4：无契约放行边界（D-2） | **`analyze`/纯只读静态扫描：允许无契约只读放行**，按 T-A3 定稿降级输出（`capabilities` 用既有封闭枚举组合、`patch: null`、`verdict.keep: []`、`metrics: {}`，stderr 打 `W-C5-NO-CONTRACT`，不改 C-1 字节，详 §A-P4），不输出可应用 patch、不执行外部适配器或测试/bench 子进程、不声称收益。**`xfast optimize`（含默认 dry-run 计划）与一切写入：必须有可定位的有效 C-5 契约，缺失 fail-closed exit 66（E-C5-09）**；显式 `--contract`/`XFAST_CONTRACT` 路径缺失绝不回退 | 统一架构 §3.5“一键 fail-closed”与 P-4“只读放行”：一键的价值是按 scope/allow_* 出可执行计划，无契约就没有禁区与验证边界；裸 `analyze` 保留 0.8 体验 |
| D-10 | P-4：非 strict `partial` 退出码与 6/7 新码 | 非 strict 默认 `partial=true` 退出码 **`0`**（若 `--fail-on` 命中质量阈值则 `1`）。人类可读提示 **`PARTIAL result (coverage N%, budget wall Ms)` 固定输出到 stderr 首行**，stdout 保持纯 YAML；机读 `partial`/`coverage_pct`/`state` 放 C-1 可选 `workflow` 对象（CR 后；旧四动词省略，`xfast optimize` profile 默认输出），`summary` 封闭 3 键不加键。可选地仅 `xfast optimize` 显式配置开启时，stdout 首行可用合法 YAML 注释 `# PARTIAL result (…)`（默认不启用）。`--strict` 返回 **`6`**；`rollback_failed` 固定 **`7`**（任何时刻绝不返回 0） | `budget_wall_s` 触墙是契约允许的收敛而非崩溃，保交互与旧脚本兼容；stderr 告警 + 机读 `workflow` 既不破坏 C-1 纯 YAML/封闭 `summary`，也不让 exit 0 掩盖未做完。6/7 数值走 CR `[CR]` |
| D-11 | P-5：安全审计放行尺度 | **1.0 GA 坚持 P0 = 0 且 P1 = 0，不接受任何 P1 书面豁免**（范围含主程序、全部官方可选包、公开供应链 P1-03 实际关闭）。**同步收紧 0.8.x 公开发布与 0.9 `--write` 开启门：也要求 P0=0 且 P1=0**（替代原产品计划允许非核心 P1 豁免的表述）。非核心包带 P1 直接从交付清单剔除 | 外部代码执行、包解压验签与批量改写放大 P1 后果；不带病发布比保包数量重要 |
| D-12 | P-5：外部适配器默认开关与 CLI/契约统一 | **外部进程类适配器（BYO + 官方可选包二进制）默认全部关闭**（`allow_packs` 默认空、白名单默认空）。统一启用规则为**“契约名单是上限、CLI 只收窄；未设非空名单时 CLI 显式旗标可一次性开启”**：当契约 `allow_packs`/`allowed_adapters` 已显式为非空名单或目标命中 `forbidden_adapters` 时，该名单/禁用项是硬上限，CLI 只能选择其子集（越名单拒绝）；仅当契约未设置非空名单且未命中禁用项时，允许用户通过当次显式 CLI 旗标一次性开启并记 `granted_by: cli_flag`。`--pack <路径>` 负责加载并本次启用可选包，BYO 单次授权用 `--adapter <id>`（旗标进 CLI CR） `[CR]`。内置表驱动默认开；用户显式给定路径的报告导入允许处理。隔离或原生验证不达标平台上，外部工具自动限为 `read-scan` 或仅 `report_import` | 首次一键不自动 spawn 机器上未知的 ruff/eslint/clang-tidy；同时消除 `--pack` 与 D-02“契约上限”的歧义。注意本规则只针对适配器启用名单，`scope.allow_test_edit` 等写边界 `allow_*` 仍只能由契约放宽（D-02 不变） |
| D-13 | 预存脏工作区与并发保护 | **允许预存脏工作区**（撤销原产品计划“默认拒绝脏文件落盘”的保守规则，因架构字节级备份已能精确恢复）：写前记录含预存脏字节的 `baseline_manifest` 与 `pre_sha256`；scan→apply 间文件被改判 `stale_input` 放弃该 patch；回滚只恢复到**本次运行前状态**（非 git HEAD）。回滚遇外部并发修改不覆盖、终态 `rollback_failed` exit 7 | 字节备份比“拒绝脏文件”更实用且不丢用户改动；TOCTOU 与防覆盖机制已由架构给出并纳入 QG13 |
| D-14 | 100% 可回滚率与外部冲突统计口径 | 指标分母明确拆开：**“回滚恢复成功率 100%”**统计未发生外部并发修改的回滚操作（恢复到 `pre_tree_hash` 哈希一致）；**“外部并发修改保护正确率 = 100%”**单独统计（必须拒绝覆盖、保留现场、返回 exit 7） | 解决原产品计划“并发冲突不计失败”与架构“该情况终态 `rollback_failed` exit 7”的口径冲突：状态码服从安全告警，指标分母清晰不混算 |
| D-15 | 四张用户清单与机读状态映射 | 报告摘要保留产品四组视图：**已保留 / 已回滚 / 被抑制冲突 / 未做及原因**；机读枚举严格采用架构 C-10 状态集，不另造枚举（映射表见 §2.2） | 既保住 Xfast 的透明交底体验，又避免 C-10 与 C-1 出现两套平行状态词 |
| D-16 | 单包与临时目录资源上限（架构建议默认确认） | 确认采纳：单可选包解压后默认 ≤256 MiB、条目 ≤10,000、压缩比 >200:1 且 >8 MiB 拒收、禁符号/硬链接；Shadow Tree 磁盘预算默认 ≤2× 扫描源文件字节（上限默认 512 MiB）；全部 run 临时目录总量默认 ≤1 GiB；外部子进程单进程 RSS 默认 512 MiB | 防解压炸弹与磁盘写满属于 1.0 默认安全预算，无需再议；可在 C-5 契约中按策略下调收紧 |

### 0.4 Top 风险（触发信号 → 预承诺取舍）

| Top | 风险（对应双方来源） | 触发信号（tripwire） | 预先承诺的取舍动作（不靠降门禁救火） | 绝不让渡的底线 |
|---|---|---|---|---|
| 1 | **地基未稳跳 1.0 / 0.8 烂尾**（产品 R-P01，架构 E-08） | alpha 仍 HOLD 或 `apply`/`verify`/VR 未闭环却提议切 1.0 分支 | 0.9 代码主线不开工；1.0 只做文档、CR 与 fixture 设计；对外只报 alpha 候选事实 | 不假设 beta.0 已发；不跳版 |
| 2 | **公开供应链与签名缺口（P1-03）**（架构 §0.1、R-5） | 0.8.x 末仍无可验证源码/构建来源与离线签名载体 | 按 CR-011 获批后落地自持 origin（不可变路径 + 墓碑）或公开仓库+CI，配合离线签名；未闭合不公开发布任何 beta/1.0 | P1-03 实际关闭，不接受书面豁免 |
| 3 | **外部工具聚合范围与代码量失控**（架构 R-1，产品 R-P09） | 出现新能力地图外域提议；单适配器需 >2 个新事实命名空间或改 C-8 协议；内置适配代码超 §1.4 预算 110%；同一工具要求支持 >3 个大版本 | 默认移出 1.0 进 1.x backlog；PM 坚持纳入须“一进一出”置换同等测试成本工具且只走 `report_import` 或 BYO（不改 C-8、不进内置二进制、不进 `verified-auto`） | 不删 fixture、不降 recall/precision/8 MiB/250 ms/180 MB |
| 4 | **slim 体积与冷启动/RSS 膨胀**（架构 R-2，产品 R-P09） | 单 PR 未压缩体积 +>512 KiB；slim UPX 后 >6.5 MiB 预警线；冷启动中位 >180 ms 或 RSS 触发 150 MB 阶梯 | 体积砍项梯队：① 报告转换器/parser 表外置签名包 → ② 非核心规则表/模型片段外置验签 → ③ 裁可选诊断展示；**验签、SHA-256、路径守卫、R01–R18、回滚与脱敏最后裁** | slim ≤8,388,608 B；Win/Linux ≤250 ms、macOS ≤150 ms；宿主 RSS ≤180 MB |
| 5 | **跨平台隔离/进程树/回滚分裂**（架构 R-3，产品 R-P08） | 任一平台一次孙进程残留、ADS/junction/symlink 逃逸或文件锁回滚失败；macOS 包子进程 `killed: 9` | 外部工具按平台能力限权：`policy_only` 网络如实标注；未过 QG14/原生项的外部工具限 `read-scan` 或仅导入；未原生验证平台一键 `--write` 默认禁用只给 dry-run | 越界写入 = 0；回滚失败绝不报 exit 0；不用 Wine 冒充原生 |
| 6 | **回滚误伤用户并发修改/脏工作区**（架构 R-6，产品 R-P08） | QG13 注入用例出现非预期文件哈希差异或新建文件残留 | 字节备份 + journal 哈希链；外部已改文件拒覆盖，保留现场与备份，报 exit 7 交人工合并；未完成 journal 阻断新开写 | 永不静默覆盖非 Xfast 当前版本的字节；禁用 `git reset --hard`/`clean` |
| 7 | **模型黑箱化、归因失真或优化震荡 A→B→A**（架构 R-4） | 任一 apply 项无规则/trace/G 门依据；同一对互斥项第 2 次反向切换；大批失败跳过 bisect | 给不出解释链的 action 降 `advisory`；确定性批次 bisect（单批 ≤8 action 且 bisect 验证次数硬顶）；**被 revert 的 action 在本次运行进黑名单禁重试**（跨轮最多 1 次不同组合） | G1–G6 硬门优先于模型；`correctness_claim.claimed=false`（I6） |
| 8 | **安全主线误信（漏洞库过期/秘密泄漏/审计阻断）**（架构 R-5/R-8，产品 R-P06/07） | QG14 金丝雀秘密 1 例泄漏；离线库超期未标 stale；验签/解压依赖未过三关 | 金丝雀泄漏即阻断合并；报告固定展示快照日期与条目数、`stale` 强提示；审计两轮前置（0.9 RC 专项预审 + 1.0 RC 全量）；不过则只发只读版或剔除问题包 | 秘密原文 0 泄漏；GA P0=0 且 P1=0；`network_enforcement: policy_only` 不吹成内核沙箱 |

### 0.5 未决项总表

#### A. T-A1…T-A5 技术条目状态（架构已确认终稿，仅剩对应 CR / 会签实施）

> 架构复核 `design/Xfast-1.0-plan-review.md` §2.1–§2.5 已对原 5 个待确认项给出**单一明确终稿**，结论并入正文与**附录 E**。以下条目不再标“待架构确认”；剩余未闭合的是 CR 起草/联署/会签与实测校准（见 §0.5 B 的 B-1…B-7），并非技术方案未定。原问题全文与当时分析保留在附录 B 作审计轨迹。

| 编号 | 技术条目 | 状态 | 终稿一句话摘要（完整参数见附录 E） |
|---|---|---|---|
| T-A1 | 模型配额、节点分配、静态双帽与跨域全序 | **架构已确认**（终稿见复核 §2.1 / 本计划附录 E.1），仅剩 C-2/C-5/C-1 CR 与实测校准（B-7） | A≤40/B≤80 是语料可编译配额**不等于 `verified-auto`**；首批 `verified-auto` 白名单资源 ≤15、安全 ≤10（可不足额）；T1 200k 分配 90k/40k/30k/10k/20k/5k + 预留 5k；内置静态 5 个 `.xfd` 双帽（无编排树则 4 个）（合计 ≤52k 节点、未压缩 ≤6.5 MiB、UPX 后模型+规则合计 ≤4.5 MiB）；跨域全序元组 `(tier_class, impact_rank, precedence, rule_id, action_ordinal)` **依次按升/升/降/升/升比较**（无平局），scope/禁区/硬预算走**前置 Guard**，不往 C-2 靠加大 `conflicts.precedence` 做跨域优先级 |
| T-A2 | 三套词表映射、`domain`/`stack` 与命名段数 | **架构已确认**（终稿见复核 §2.2 / 本计划附录 E.2），仅剩 C-2/C-5 S 级与 B3 CR（B-5/B-6） | C-2 `domain` 可选默认 `speed`（省略）；`stack` 只新增 **`generic`**（非 `cross`）；C-5 `language` 补 **`swift`** 并按唯一映射表对应 `stack`；C-1 `run.stacks` **不扩枚举**（只投影冻结 7 值按 ASCII 升序输出，纯 Rust/Go/Java 未命中 7 值时输出 `[]`，schema 无 `minItems` 合法）；`ruleId`/`evidence.fact` 遵守 3–5 段命名约束 |
| T-A3 | 无契约 `analyze` 的 C-1 输出字段 | **架构已确认**（终稿见复核 §2.3 / 本计划 §A-P4 与附录 E.3），仅剩 CLI 文档与测试断言 | 不改 C-1 字节、不扩 `degraded_reason`：`analysis: "partial"` + `measurement: "unavailable"` + `degraded_reason: "no_runtime_metrics_imported"`，`patch: null`、`verdict.keep: []`、`estimated_total_gain: "none"`、`metrics: {}`；精确原因走 stderr 单行 `W-C5-NO-CONTRACT`（机读 `contract_missing` 放 C-10 或 CR 后 `workflow.contract_status`） |
| T-A4 | 回滚旗标、预检、`run_id` 与 `run_seq` | **架构已确认**（终稿见复核 §2.4 / 本计划 §2.2、§2.4 与附录 E.4），仅剩 CLI/C-10 CR | 已结束 run 回滚 `--write` 即可（免 `--revert-on-fail`）、未完成 journal 恢复需双旗标；回滚前**全量哈希预检**（任一冲突 0 写入 exit 7）；`rollback` 不依赖 C-5 契约、不因无契约 66 拒滚；`run_id` 为 `sha256:<64hex>` 内容哈希，`run_seq` 存本地子目录与 C-10 元数据区、**不进 `run_id` preimage** |
| T-A5 | `policy_only` 证据边界与 C-9 验签/容器 | **架构已确认**（终稿见复核 §2.5 / 本计划 §2.4 与附录 E.5），仅剩依赖三关（B-1）与 C-9 CR | 外部工具自报指标与安全结论标 `imported` 不作 `measured`；`policy_only` 下外部安全结果不作 `keep` 安全验证证据（安全 keep 仅靠内置离线断言 + G 门）；主进程自测物理量可作 `measured` 但须并列标 `network_enforcement: "policy_only"`；C-9 定死**纯 Ed25519 + Stored ZIP（method=0）**（`manifest.sig` 128 hex+LF），验签 crate 离线三关仍 **BLOCKED**（B-1） |

#### B. 流程、会签与外部环境未决项（非技术分歧，按 CR/资源流程推进，不得当作已完成）

| 编号 / 类别 | 未决事项与当前证据 | 状态与阻塞范围 | 解除责任方与条件 |
|---|---|---|---|
| **B-1** 验签依赖三关（环境/依赖 BLOCKED） | 实测本沙箱 `~/.cargo/registry` 无 `ed25519-dalek`/`ed25519-compact`/`curve25519-dalek` 缓存，GitHub 访问 403 离线约束仍在；OpenSSL 3.5.10 发布侧签名已实测可用（rc=0、64B 签名） | **BLOCKED**：C-9 安装器编码落地、QG14 包验签阻断开启。严禁手写椭圆曲线/群运算绕过依赖 | 构建发布 + 架构 + 安全：固定 crate 精确版本（`ed25519-compact` 或 `ed25519-dalek` 最小 feature 实测 `cargo bloat` 后二选一）→ `cargo vendor` 入离线构建源 → 过 SPDX 许可、slim ≤8,388,608 B、`unshare -n` 全离线构建三关 → 加 OpenSSL 签名 ↔ Rust 验签交叉互操作 fixture |
| **B-2** 公开供应链 P1-03（BLOCKED 公开发布） | 安全审计 r4 P1-03 OPEN；CR-011 自持 origin 仍 draft 未批准 | **BLOCKED**：0.8.x 公开发布、0.9 对外分发、1.0 GA（E-08-5/E-10-7） | 构建发布 + 安全审计 + PM：公开仓库 CI 或 CR-011 获批 origin 落地（不可变路径、`index.json`、墓碑撤回）+ 离线可验证数字签名（公钥指纹公开），审计复测关闭 |
| **B-3** 原生平台与参考真机（环境 BLOCKED） | 本环境无原生 Windows（非 Wine）/macOS runner 与 2C4G SATA SSD 认证机 | **BLOCKED**：E-08-4、E-09-5、E-10-5、E-10-6 及对应平台 `--write`/外部适配器开放 | 测试 + 构建 + 用户资源方：提供原生 runner 与 2C4G SATA 机实测；或按规则书面缩减认证矩阵/参考基线口径并在 RELEASE 明示（不偷换高配机冒充） |
| **B-4** C-1 既有签字/澄清债（流程 BLOCKED） | CR-012 缺 Rust 核心联署与用户追签；C-1 §4.5“忽略未知键” vs `additionalProperties:false` 冲突未澄清；CR-010 B1（手写 emitter 字面）/B2（QG9/10/11，含 QG9 `stats.nodes` 全局累计口径）未会签 | **BLOCKED（流程）**：C-1 `workflow`/`models[]` MINOR CR、E-08-1 | 架构 + Rust 核心 + PM + 测试 + 用户：先闭 CR-012 与 §4.5 澄清，再做 0.9 C-1 MINOR CR 与 B2 会签 |
| **B-5** C-5 B3 与 VR1–VR7 实现（实现/流程 BLOCKED） | D-1 VR1–VR7 未实现、D-2 当前放行、首句“没有契约不扫描”与 D-09 冲突、`language` 无 `swift`、md §2.6 漏 `cpu_cores`/`memory_mb`；另 C-6 若用于交接需定稿、C-7 闭 C1–C4（T-36 未实现前如实标未运行） | **BLOCKED**：一切 `xfast optimize`（含 dry-run，无契约 exit 66）与 `--write` 的合法契约底座 | Rust 核心 + 架构 + PM + 安全：实现 VR1–VR7 反例全拒 → B3 CR 写入 D-09 文案与首句修订、`language` 补 `swift`、`toolbox`（`allow_packs`/`allowed_adapters`/`forbidden_adapters`/`primary_goal`）并补漏表 → B3 冻结 |
| **B-6** 新契约/字段/CLI CR 未走（流程未决） | 提议 C-8/C-9/C-10 编号尚未在 `contract-freeze-record.md` 正式登记；C-2（`domain`/`generic`/冲突组与 policy）、C-5 词表映射、C-1 `workflow`/`models[]`、退出码 6/7 与 CLI（`optimize`/`rollback`/`--strict`/`--pack`/`--adapter`/`--goal`/`--measure-baseline`/`--run-seq`/`--state-dir`）CR 均未起草联署；QG8–Q14 待对应会签 | 阻塞 0.9 RC 阻断门与 1.0 GA（E-09-1 / E-10-1 禁带 draft 契约发 GA） | 架构牵头起草，先登记 C-8/C-9/C-10 编号防撞号；Rust 核心联署（C-2 加模型，C-5/QG/退出码/CLI 加 PM/测试/安全会签）；rattle/antt 零外带与官方包选品许可（GPL/AGPL/SSPL/不可再分发只走导入或 BYO）同步审查 |
| **B-7** 静态模型配额实测校准（待验证） | `xfd-header.md` 注明 `leaf_payload` 编码仍需模型确认；0.8 全量 18k 节点森林尚未在 alpha 交付（r4 为 72 节点规则链）；T-A1 双帽与节点分配目前是**预算值非实测值** | 不阻断本计划定稿，但**阻断“配额/容量已验证 PASS”的宣称**与 0.9 容量硬承诺 | 决策树模型 + Rust 核心：0.9 早期用真实 Rule IR 编译 `resource.xfd`/`security.xfd` 原型，实测 `header.nodes`、各段字节、UPX 后模型+规则增量与单 Hit `decision_path`（≤32）；超帽按附录 E.1 砍项梯队回调子集或外置可选包，不降 QG2 recall/precision |

---

## 1. 产品范围、定位、三主线与聚合优先级

### 1.1 目标用户与核心场景

| 优先级 | 用户画像 | 痛点 | 对 1.0 的硬要求 |
|---|---|---|---|
| 主要 | 独立开发者与 2–20 人小团队（Web / 全栈 / Python 为主） | 中低端笔记本（2C4G/4C8G）无专职性能/安全岗；不知先改哪、改完有没有变好、资源为何被吃满 | 单文件免环境、离线可跑、默认 dry-run、收益可复测、可撤回 |
| 次要 | 企业内网 / 隔离网研发团队 | 不能连云漏洞库/AI/SAST；要求每次改动可审计、可复现 | 锁定语料与公告快照哈希可核对、逐字节确定的计划、台账脱敏 |
| 补充 | CI / 质量门维护者 | 想拦危险改动与回归，反感自动提交 PR | dry-run 稳定报告、`--strict` 非零退出、C-1/SARIF 消费，绝不自动 git commit/PR |

核心场景（承接原产品计划 SC-1…SC-6）：
1. **低配机全栈开发治理**（SC-1）：dev server 启动慢、CPU 争抢、构建缓存膨胀 → 速度 + 资源五子域体检与有证据的配置/代码优化。
2. **遗留项目接手一键体检计划**（SC-2）：`xfast optimize` 默认 dry-run 出四清单计划与冲突裁决，确认后再加 `--write --revert-on-fail`。
3. **离线交付安全底线自查**（SC-3）：硬编码秘密（只报位置与掩码指纹）、关 TLS 校验/危险反序列化/CORS 误配、本地离线漏洞快照比对（带快照日期与 `stale`），零联网。
4. **脚本/测试后台残留修复**（SC-4）：测试后 watcher/子进程/定时器未关导致进程不退出 → 定位并模板修复，探针验证按时退出且测试全绿。
5. **巨型仓库分档摸底**（SC-5）：XL 强制先 T0 全量再 hot 子集（≤5%）T1/T2；触预算在 stderr 首行输出 `PARTIAL` 提示并在 `workflow` 给出覆盖率，不说“分析完成”。
6. **事后精确反悔**（SC-6）：`xfast rollback <run_id>` 撤销某次运行保留的改动；若用户事后手工改过同一文件则拒绝覆盖并保留现场。

### 1.2 与 0.8 的差异与“聚合 / 不聚合”边界

| 维度 | 0.8 设计目标与 r4 当前实况 | Xfast 1.0 目标 |
|---|---|---|
| 范围 | 性能速度优化；r4 为 12 条 React 启发式链 + 部分 facts，无 apply/verify | 速度 + 资源五子域 + 安全四层；`verified-auto` 白名单模板经 G1–G6 闭环 |
| 输入 | C-5 未冻结（D-1/D-2），0.8 裸跑依赖目录猜测 | 一键与写入强依赖 C-5 冻结契约（含 `forbidden_paths` 非空、VR1–VR7）；`analyze` 无契约只读降级放行 |
| 模型 | L1/L2/L3 决策森林设计（约 1.8 万节点目标）；r4 尚未完整交付 `.xfd` 森林 | 多域独立 `.xfd`（路由/速度/资源/安全/策略）+ 模型清单哈希绑定，C-3 格式不改；非 LLM、无运行期训练 |
| 外部关系 | C-4 专用于 pyagent profile（封闭命令）；导入 Lighthouse/profile | 四轨聚合（内置表 / 报告导入 / BYO / 官方签名包），C-8 三命令只读协议 + C-9 清单验签，外部永不直写真实工作区 |
| 回滚 | 设计为 apply 默认 dry-run + ledger；r4 未交付 apply | journal write-ahead + 字节备份 + 无 git 精确回滚 + bisect + 崩溃恢复 + `xfast rollback` |

**聚合什么**：
1. 锁定上游 commit 与许可证的性能/资源/安全**规则语料**（构建期抽取 → Rule IR → 冲突求解 → 人工 review → 校准编译为 `.xfd`，运行期绝不读博客生成规则）。
2. 标准化**外部产物导入**（SARIF 受限子集、CycloneDX SBOM、Lighthouse JSON、py-spy/cProfile 产物、用户离线生成的包审计 JSON 等）。
3. **本机已安装工具的只读能力（BYO）** 与**官方离线签名可选包**（仅用户显式开启后，通过 C-8 `probe/scan/plan` 与 Shadow Tree 接入）。
4. 多域 `.xfd` 模型与预置工作流策略模板（模板只预置参数、域权重与批次策略，可在契约范围内收紧，不突破硬门）。

**不聚合（与 1.5 非目标互证）**：
- 需要云账号/联网 API/在线商店才能工作的工具（只允许导入其离线导出报告）。
- 第三方二进制的在线下载、自动包管理器安装（`pip/npm/cargo/brew`）、自签公钥自证或验签失败的包。
- GPL/AGPL/SSPL/不可再分发许可证的工具二进制进官方包（此类工具仅允许 `report_import` 报告导入或用户自行 BYO）；rattle/antt 任何对外包零夹带（C-7 §9）。
- 动态库插件（`cdylib`）、WASM 运行时、常驻守护进程/watcher、主动 PoC 攻击/渗透执行型安全工具（1.0 核心只做静态、公告匹配与导入）。

### 1.3 三条主线产品定义与标签统一

**自动化等级标签（全产品唯一一套，不用 L0/L1 以免与模型层混淆；复用/映射 C-2 `automation`）**：
`import-only`（仅导入展示外部产物，对应 C-2 `import_only`）→ `read-scan`（只读静态判定与建议，对应 `advisory`）→ `plan-only`（给计划/patch 不自动落盘）→ `verified-auto`（可进一键 `--write` 白名单，对应 `auto` 且逐项签入白名单）。运行时实际自动化等级 = `min(清单声明上限, 契约策略允许, 档位允许, 平台隔离与测量能力)`，模型不能自行升级标签。

**证据来源标签（指标统一用架构三标签 + 缺测态，取代原产品计划另一套重叠词汇）**：
- `measured`（本次同机实测）、`imported`（外部导入产物）、`estimated`（静态估算，报告须带 `estimated=true`）、`unknown`（未采集/平台不支持）。
- **缺测绝不填 0**：C-1 `metrics` 只放实际测得的非负 number 值（键名必须含点号，如 `sys.peak_rss_kb`）；未测指标放 `budgets[]` 且 `observed: null, status: unknown`。`imported` 与 `estimated` 可展示但**绝不计入“本次已验证收益”汇总**。

| 主线 | 产品定义与范围（In） | 默认自动化与验证 | 边界（Out） |
|---|---|---|---|
| **速度 Speed** | 现有 5 栈代码性能规则补齐 + 构建/懒加载/冷启动配置；无 bench 不声称实测性能改进（只报结构性发现或 `estimated=true`） | T0 无 patch；T1 默认档（白名单 A 级模板 `verified-auto`）；T2 须 `bench` 中位数+MAD 前后对比；T3 只出重写提案**永不自动应用** | 不跳过安全校验换速度；不虚构全量 AST（启发式 `--extract` 结论如实标部分覆盖） |
| **资源 Resource** | 五子域：① CPU（`sys.cpu_ms`：并发争抢、watcher 范围、忙等）② 内存（`sys.peak_rss_kb`：无界缓存、驻留）③ 磁盘（`sys.disk_read_kb`/`sys.disk_write_kb`/`sys.artifact_mb`：目录精确字节、误打包 sourcemap/大资源）④ 启动（`sys.startup_ms`：按 entrypoint 里程碑 cli 首行/http 健康检查/worker 就绪，cold 与 warm 严格分开）⑤ 后台（`sys.bg_procs`、可选 `idle_cpu_pct`：残留子进程、未关句柄） | Xfast 自身预算全硬门；目标侧规则默认 `read-scan`/`advisory`，模板过闸后按白名单进 `verified-auto`；每个 keep 须过跨线非回归门（D-08） | 不改 OS 电源/虚拟内存/亲和性全局设置；不杀非项目进程；不强删用户目录（删除类仅给建议）；不把 OS 物理磁盘带宽节流当承诺 |
| **安全 Security** | SEC-1 代码/配置静态（危险执行/求值、不安全反序列化、关 TLS 校验、危险 CORS、debug 遗留）；SEC-2 依赖离线核查（锁文件解析 + 离线公告快照 + CycloneDX SBOM 导出）；SEC-3 秘密扫描（私钥/token 高置信模式，`.gitignore`/日志泄漏提示）；SEC-4 容器/运行配置安全（root 运行、特权容器、未固定 tag 等） | 安全默认 `read-scan`/`advisory`（架构四级标签中的只读层）；**仅极窄白名单纯机械模板进 `verified-auto`**（产品+安全审计双签逐项签入）。`allow_dependency_change=false`、`allow_test_edit=false` 不变；**`.github/**` 按 VR7 最保守解释只读 advisory、永不自动 patch**（采纳架构 §4.4.2） | 不承诺零业务逻辑漏洞；依赖版本升级默认不自动改（锁文件变动即 unsafe）；秘密替换为环境变量属逻辑改动不自动应用；`.git/**`、`.xfast` 非本模块文件、包安装目录永不写 |

> **安全结论标签收敛说明（采纳 T-A5 终稿口径）**：原产品计划另设 `verified`/`advisory`/`unverified` 三级结论标签，与 G 门 `unverified` 和 C-2 `automation` 词义重叠。合并后统一为：用**自动化等级标签**表示能否改、用**证据来源标签**（`measured`/`imported`/`estimated`/`unknown`）表示**物理指标数字怎么来的**、用 `verification_status`（`verified`/`unverified`）表示验证是否完成。安全扫描结论本身用 `verification_status` + 证据来源标签组合表达，**不把漏洞扫描结论标作 `measured`**（`measured` 仅用于 Xfast 主进程在独占测量窗亲自采样的物理指标，见 §2.4 与附录 E.5）。

### 1.4 四轨聚合、优先级与反“清单化”机制

**四轨与版本优先级映射**：

| 轨道（架构 ADR-017） | 产品定位与优先级 | 数量配额与计数规则（D-05/D-06 细化） | 启用与安全边界 |
|---|---|---|---|
| 轨 1：内置表驱动（`builtin_table`） | **P0 主力**：自研轻规则、跨栈配置/锁文件解析（`package.json`/构建配置、npm/pnpm 与 Python 锁文件、`Dockerfile`/`.gitignore` 等）与轻量探测 | 编译进 static 表（单表 ≤200 行）；不占外部进程配额；受 slim 8 MiB 与新增代码预算约束 | 默认启用；零外部子进程，直接走内置事实与模板 |
| 轨 2：报告导入（`report_import` / `import-only`） | **P0 主力**：SARIF 受限白名单子集（只映射已登记 rule_id，未映射计 `imported_unmapped` 不静默丢）、CycloneDX、Lighthouse、profile、离线 audit JSON | 按**格式/schema 家族**计 K 种；每条导入格式可附“经 fixture 验证的兼容报告来源”列表，但与官方包/BYO 数字分列 | 不执行第三方代码，处理用户显式路径或契约声明的报告文件（不主动全盘搜）；导入文件 ≤64 MiB、深度 ≤64、URI 百分号解码后再做路径遏制（防 `%2e%2e%2f`），解析失败整文件拒用不用半截数据出 safe 结论 |
| 轨 3：BYO 本机工具（`byo-local`） | **P1 精选**：Ruff、ESLint、支持离线模式的扫描器等（选品经准入评分定） | 正式支持矩阵内与官方包工具按 `tool.name` 去重计外部进程工具数（0.9 ≤3 种、1.0 GA ≤8 种；超配额只能 `experimental` 单列或不列）；BYO 适配器在支持表中**单列** `tool_source: byo-local` | **默认关闭**，按 D-12 统一规则启用（契约名单为上限，未设名单时 CLI `--adapter <id>` 一次性开启）；校验路径与版本（建议核对 sha256），版本不符默认拒用；结果复测仅在相同工具哈希下继承 |
| 轨 4：官方签名可选包（bundled packs） | **P1 少量精品**：第三方工具二进制 + 适配器 + 规则/模型片段 + 许可/SBOM + `manifest.json` + `manifest.sig` | **一工具一包**：0.9 目标 2 个（计入外部进程工具去重总数 ≤3）；1.0 GA **承诺 ≥3 个（基线）、目标 4 个、硬上限 ≤5 个**，且**服从 D-11 P1 剔除优先级**（剔除后按实际过审计数披露并写范围缩减） | **默认关闭且安装≠启用**：仅本地路径安装（绝不联网下载），Ed25519 验签/逐文件 sha256/SBOM/许可全过后原子 rename 到 `0700` 内容寻址缓存；运行按 D-12 规则经 `allow_packs` 或 `--pack <路径>` 授权。显式 `--pack` 验签失败 exit 5 fail-closed；隐式索引发现坏包禁用并记录 |

**准入与反清单机制（产品硬制度，不变）**：
1. **五道硬门（任一不过直接拒）**：许可允许再分发与静态使用；离线可运行不连云；非交互、`argv` 直传不拼 shell、输入输出字节与时长可限；判据确定且有可构造 fixture；输出能映射到已登记 `Fact`/`Metric`/`CandidateAction`（只产自由文本的工具最多算外部附件索引，不算接入）。
2. **评分与一进一出**：五硬门过后按痛点契合 30 / 规则可编译性 25 / fixture 与误报可控 20 / 离线可得性 15 / 边际成本 10 打分，≥70 进候选。触及 §0.4 Top 3 tripwire 的新增项默认进 1.x backlog；坚持进 1.0 必须**一进一出置换**同等测试成本项，且不得因此削减 QG 测试。
3. **正式支持三件套**：① 锁定工具版本/commit + ≥20 个正负边界 fixture（导入解析器含畸形/超大/重复键反例）；② 字段到事实/规则的映射与冲突裁决表；③ 本机无工具时的降级声明（跳过并标 `tool_unavailable`/降级原因，不崩溃、不联网下载、不假装跑过）。缺一件即只标 `experimental`，不进正式支持矩阵主表。
4. **外部工具永不直写工作区**：C-8 只有 `hello/probe/scan/plan` 四命令、**无远程 `apply`**。只产 `plan` diff 或结构化 edit 的外部工具，其 patch 仍须主机过 G1/scope 检查后由 `xfast-patch` 落盘；只支持原地 `--fix` 的工具只能在 **Shadow Tree**（隔离副本、禁外部 symlink、临时盘预算受限）运行生成 diff，再回主机走同一套校验。不支持稳定排序/确定输出的工具结果只能作 `import_only` 参考，不进 `verified-auto`。
5. **新编程语言代码栈边界**：1.0 不为 Go/Java/C++/Rust 等新建代码级 L2 规则树（无锁定语料与标注基础）；跨栈配置/依赖/容器规则与外部报告导入不受此限，未识别语言在 `coverage` 如实报未覆盖文件比例。

### 1.5 非目标（1.0 Non-goals 合并定稿）

1. 任何 LLM / 神经网络推理 / 在线 AI API、自然语言生成命令或补丁、运行期读文章生成规则、运行期在线重训或热更新模型。
2. 默认落盘、单旗标绕过 `--revert-on-fail`、`--yes`/`--force` 跳过回滚保护。
3. 操作系统级清理与调优（注册表、系统服务、驱动、电源计划、交换分区、系统临时目录清理、杀非项目进程）。
4. 自动 `git commit`/`push`/开 PR；回滚使用 `git reset --hard`/`git checkout --`/`git clean` 或直接改 `.git/**`。
5. 云端 SAST/DAST/在线漏洞库/在线 CrUX/RUM、运行期自动下载工具/包/模型/漏洞库、在线插件商店（CR-011 获批发布源与本地离线包下载后的导入是两回事，Xfast 进程内永不发 HTTP 下载包）。
6. 动态库插件、`cdylib` ABI、WASM 运行时、常驻 daemon/watcher/开机自启/后台定时更新、自动遥测上报（保持 `feedback export` 显式手工脱敏文件）。
7. 通用 JSON Schema 引擎、回溯正则引擎（ReDoS 风险，改用手写限长有限模式解析器）、`rayon`、`serde_yaml` 输出端等违反 ADR-015 的重型依赖。
8. 主动攻击/PoC 渗透执行型安全能力、业务逻辑漏洞“全检出”承诺、“零 finding = 代码安全”承诺。
9. 1.0 扩新编程语言代码级 L2 栈、多契约跨仓原子 monorepo 事务（1.0 单根单 C-5；monorepo 可圈 `allowed_paths` 子集，或由 CLI 串行跑多个独立子契约工作流——各自独立预算、独立回滚点，报告层只读索引汇总，**不合并成一个跨子项目原子回滚事务**，跨包锁文件联动默认 `unsafe`）。
10. IDE 插件、LSP、Web UI（延续 v0.8 Out；macOS Developer ID 签名与公证仍非 1.0 承诺，ad-hoc 签名规则不变）。

---

## 2. Interlock 工作流、CLI 与默认安全约束

### 2.1 代号、CLI 动词与 `run.mode` 兼容

- **正式英文代号**：`Interlock`（产品功能代号，所有文档、计划、对外说明统一使用；用户命令不用这个抽象名词）。
- **为什么选 `xfast optimize` 而不是 `xfast run`**（D-04）：
  1. **自解释**：`optimize` 直接说明这条命令“对项目做优化编排”；`run` 与 `npm run`、`cargo run` 习惯高度重叠，容易被理解为“运行项目的入口程序”或通用脚本执行器。
  2. **保留既有四动词资产**：`analyze`（只读分析）、`plan`（单域计划）、`apply`（单步改写）、`verify`（复测）的脚本与语义完全不变；`xfast optimize` 是上层编排入口，不是替代旧命令的新名字，也不给旧命令加隐式 `--all` 改行为。
  3. **不与代号纠缠**：`Interlock` 重概念、适合解释机制；`optimize` 短、直观、适合敲在终端和写进 CI。回滚用 **`xfast rollback`**（按 `run_id` 撤销，配 `--run-seq N` 消歧，或恢复未完成 journal），不新增 `recover` 平行动词以免分散入口。
- **C-1 输出兼容 `[CR]`（M-3 定稿）**：`run.mode` **不扩枚举**（继续用 `analyze`/`plan`/`apply`/`verify`）：`xfast optimize` 默认 dry-run **固定映射 `run.mode: "plan"`**，`--write --revert-on-fail` 执行态**固定映射 `run.mode: "apply"`**（C-1 schema 无按 `mode` 条件必填的字段，`patch` 本就必填且允许 `null`）。工作流详情（含 `partial`、`coverage_pct`、`state`）放 C-1 可选 `workflow` 对象（CR 后；旧四动词默认省略保 golden 字节不变，`xfast optimize` 新命令 profile 默认输出）与新 **提议 C-10** 审计报告。

### 2.2 用户旅程与“四张清单”状态映射

1. **准备契约**：用户编写或确认 `xfast.project.json`（可用辅助生成草稿，但构建/测试/禁区由用户确认；`forbidden_paths` 必填非空）。无契约时按 D-09：`analyze` 只读降级放行，`xfast optimize` 直接 exit 66 并提示补契约。
2. **一键体检计划（默认，零写入）**：运行 `xfast optimize`。默认纯静态 `contract → scan → plan → report`，目标目录连 `.xfast` 都不创建（报告输出到 stdout 或用户显式 `--report-dir`/`--report` 指定路径；C-10 同步输出到显式目录或 stdout）。仅当用户显式加 **`--measure-baseline`** 旗标（M-2 定名，走 CLI CR）时才在隔离 `run_tmp` 中跑 `bench` 并明确提示启动了哪些子进程；`run_tmp` 默认在目标根目录之外的系统私有临时目录（`0700`）或由 `--state-dir` 指向非目标路径，绝不在目标内建临时目录（防父目录 mtime 变化）。
3. **阅读计划**：报告给用户四组视图与预计验证成本（分析耗时、外部工具耗时、预计 verify 耗时分开列，禁止混称“60 s 全流程”）：
   - 已就绪可自动批次（每条带规则 ID、`decision_path`/策略依据、影响域、`verify_cmd`、预计风险与批次分组）；
   - 需要人工确认（`needs_confirm`：`plan-only`、安全非白名单、触及依赖/公开 API 但未开 `allow_*` 等）；
   - 被抑制/冲突（带 `overruled_by` 与原因）；未做及原因（外部适配器未开启/不可用、无 bench、超预算、T3 仅提案、越 scope）。
4. **显式授权执行**：加 `--write --revert-on-fail`（可另配 `--atomic-all` 选择“任何非预期失败全部回到起点”的原子严格模式，默认关闭采用逐批 keep/revert）。`needs_confirm` 项默认**不进入一键自动写批次**（仅交互提示用户单独走 `xfast plan`/`xfast apply` 审查；非交互 CI 同样不执行）。每批：写前字节备份与 journal fsync → 原子 rename 落盘 → G1/scope 复核 → 串行 `build`/`test` → 独占测量窗跑 `bench`/资源指标 → G1–G6 全过 `kept`，失败/中性/未验证进入**确定性 bisect**（按原顺序中点切半，单批 bisect 验证次数上限如 ≤6 且受 `budget_wall_s` 约束；预算不足时未证明子批整体回滚）→ 未保留项字节恢复。
5. **事后撤销与中断恢复（T-A4 定稿，M-7）**：`xfast rollback` **只依赖本地 journal/字节备份，不重新要求 C-5 契约存在（绝不因无契约 exit 66 拒滚）**。
   - 调用 `xfast rollback <run_id>`（位置参数只收纯 `sha256:…` 或纯 64hex）默认先输出回滚预览（将恢复/删除的文件与全量哈希预检结果），加 `--write` 执行恢复：**已结束 run 只需 `--write`**（不再要求 `--revert-on-fail`）。恢复前先做**全量哈希预检**——逐文件核对当前磁盘 sha256 等于该 run 的 `post_write_sha256` 才动手，**任一冲突默认 0 写入直接 exit 7**（不会写一半再发现冲突），恢复目标为该 run 的 `baseline_manifest`（`pre_tree_hash` 状态）。
   - **恢复未完成崩溃 journal**：任何新写命令默认拒绝启动并提示先 `xfast rollback` 恢复；此类系统状态不确定的恢复**必须双旗标 `--write --revert-on-fail`** 确认 `[CR]`。
   - **多实例消歧**：同一 `run_id` 有多个 `attempt-N` 时，默认选中序号最大且尚未完全回滚的实例并在预览中明确显示所选 `run_seq` 与该实例 `pre_tree_hash`；精确指定用 **`--run-seq N`** 旗标 `[CR]`。回滚记录在 C-10 关联原运行 `rolled_back_run_id`，不与被撤销 run 混成一个内容身份。
   - **stdout 纯净与失败告警**：`rollback` 预览默认 stdout 输出人类可读文本（它不是 C-1 报告动词），支持 `--format json` 输出 C-10 结构子集；若加 `--report` 导出 C-1，则必须完整合法 YAML（`run.mode: "apply"`，`workflow.state` 标回滚态，`[CR]` 后），绝不半截 YAML 混裸文本。回滚前预检失败或执行后任何文件哈希不符 → **`ROLLBACK FAILED / MANUAL RECOVERY REQUIRED` 固定输出到 stderr 首行**，保留现场与备份，stdout 不混错误裸行，退出码固定 **`7`**。

**外层状态机与候选状态（采用架构方案，命名为 Interlock 状态机）**：

- **外层阶段状态**：进行中 `contract`、`scan`、`plan`、`apply`、`verify`、`report`；异常收敛中 `aborting`、`rolling_back`；终态 `succeeded`、`partial`、`failed`、`cancelled`、`rollback_failed`。
- **迁移铁律**：模型从不直接推进状态机；迁移只由 Guard 判定、预算（80% 停发新批、100% 收敛）与信号事件（首次 SIGINT/SIGTERM 进 `aborting`、二次强退留 journal）驱动；每次状态迁移先写 journal 并 fsync，再执行副作用，最后写完成记录。
- **候选 action 状态与四张摘要清单映射（D-15）**：

| 报告给用户的摘要分组 | 对应 C-10 `items[]` 机读字段（枚举沿用架构 §3.2 原值） | 说明 |
|---|---|---|
| **已保留（kept）** | `status = kept` | 已落盘且 G1–G6 全过并写 ledger |
| **已回滚（reverted）** | `status = reverted`（细分 `verify_reason`: `test_failed`/`metric_regression`/`neutral`/`budget_exhausted` 等；验证超时或未完成导致未保留的 `verification_status: unverified`） | 工作区字节已恢复，证据里保留 `unverified` 原因，绝不把未验证改动留在工作区 |
| **被抑制 / 冲突（suppressed）** | `status = rejected` 且带 `overruled_by` 或冲突类 `reason_codes`（对应 C-2 冲突组或跨线非回归护栏败方） | 显式写明被哪条规则/动作压制，不静默丢弃 |
| **未做及原因（unresolved）** | 其余 `status = rejected`（`blocked_by_scope`/`forbidden_path`/`allow_dependency_change_false`/`automation_advisory_only`/`tier_t3_proposal_only`/工具未启用等）+ dry-run 下未落盘的 `status = admitted, dry_run: true` | 每一项给出精确原因码与下一步建议（如开 `allow_packs`、补 `bench`、单独人工 apply） |
| **置顶告警（不计普通四组，stderr 首行强提示 + `workflow.state` 机读）** | `status = revert_failed` 或外层终态 `rollback_failed` | 退出码固定 `7`，要求人工恢复；stdout 保持纯 YAML |

### 2.3 模型在工作流中做什么、不做什么

| 节点 | 决策者 | 输入 → 输出 | 硬约束兜底（模型永不可越权） |
|---|---|---|---|
| 路由 `route`（scan 内） | L1 Router `.xfd`（模型） | `repo.*` 事实 → 激活栈与适配器建议 | 未安装/未验签/未开启/平台不符的工具一律跳过；用户排除列表优先 |
| 规则判定 `infer`（scan/plan） | 各域 L2 `.xfd`（模型） | 事实位图/数值（`sys.*`/`sec.*` 等）→ `Hit{rule_id, confidence, span}` | 只允许已加载 Rule IR 内规则；`import_only` 规则缺证据不得判真；L1 门控防跨栈误触发 |
| 候选排序 `rank` / 模板选择 `choose_template` | L3/策略 `.xfd`（模型） | Hit + 风险成本 + `hist.*` 台账 → 优先级权重/封闭模板 ID（或“不建议自动改”） | 模型**不能**把 `advisory` 提升为 `auto`；模板不在预注册白名单即回落 advisory；被硬门否决时记 `gate_overrides[]` |
| 跨域冲突与批次顺序 | 前置 Guard + 策略表 + DAG（纯执行；策略树只给排序权重） | **前置 Guard（不可由元组覆盖）**：安全硬约束与正确性（测试不红、G6 安全门）> `scope`/`forbidden_paths`/契约硬预算；Guard 通过后按跨域全序元组 **`(tier_class, impact_rank, precedence, rule_id, action_ordinal)` 依次升/升/降/升/升** 决胜（`tier_class` 由 `primary_goal`/域映射，不因安全硬约束打分；细则见附录 E.1，T-A1 定稿） | 冲突边（路径重叠、C-2 语义冲突、共享锁文件/端口、显式 `depends_on`）确定性成图；成环整环降 `plan-only`；同文件/耦合冲突串成 size=1 微批，独立低风险合并每批 ≤8 action 或 ≤20 文件 |
| 规模/档位/并发定档 | 确定性公式终裁（模型只可给初值建议） | scale/tier/workers | `model-tiers` 定档公式（含 `max_tier`、无 bench 降 T1、XL 两段 T0 先行、RSS >170 MB 降 T1），每次降档写 `tier_reasons[]` |
| 状态迁移、diff/G1、落盘、备份回滚、`build/test/bench` 执行与统计、`keep`/`revert`、报告序列化 | **纯执行（无模型）** | 契约命令原文 + G 门函数 | 状态迁移等纯执行项在报告中标 `decision_source: state_machine`/`gate`/`policy`（非树决策处不伪造 `decision_path`）；G1–G6 任一 fail 不得 `kept`；被 revert 项单次运行内黑名单禁止重试，防 A→B→A 震荡 |

### 2.4 默认 dry-run、回滚、离线/安全与并发硬约束

- **dry-run 三层红线**：① 源文件 0 改动、目标目录 0 新增文件（含 `.xfast` 与临时文件，journal 存内存或 run_tmp 退出即删，**`run_tmp` 默认建在目标根之外的系统私有临时目录 `0700` 或由 `--state-dir` 指向非目标路径，绝不在目标内建临时目录改父目录 mtime**，M-2）；② 默认不启动外部验证子进程，显式 `--measure-baseline` 开启基线测量时临时/缓存目录全部指向 run_tmp，扫描前后哈希审计确认无声明外写入；③ dry-run 计划（含 action 列表、顺序、DAG、批次、`decision_path`、`tier_reasons[]`、拒绝码）在相同源快照/契约/模型包 sha256/旗标下**逐字节相同且 `workers=1/4/8` 相同**。
- **回滚硬约束（T-A4）**：不依赖 git 或 `.git` 存在（`.git/**` 永不读改写入备份，不执行任何 git 写命令），**也不依赖当前存在 C-5 契约**；状态存储根目录（默认项目 `.xfast` 权限 `0700`；若 `.xfast` 在 `forbidden_paths` 或由 `--state-dir` 指定，则用指定私有目录）下按 **`runs/<64hex>/attempt-<run_seq>/`** 分层保存 `baseline_manifest`、原文件字节副本与链式 sha256 journal（`<64hex>` 目录名不带序号）；同目录临时文件原子 rename 保留权限；**回滚执行前全量预检**当前 sha256 与 `post_write_sha256`（任一不符即 0 写入退出 exit 7），外部改过则不覆盖、保留备份与现场；新建文件只在未被用户改动时才删除；全量恢复后树哈希必须等于 `pre_tree_hash`。
- **路径与跨平台防线**：根目录 canonicalize 前缀遏制、拒符号链接逃逸（**默认拒绝写入符号链接目标文件**）；写前复核 `pre_sha256` 防 TOCTOU；Windows 拒盘符相对路径、UNC、NTFS ADS（`:`）、保留设备名、尾随点/空格与大小写折叠冲突；macOS case-insensitive 卷检测大小写冲突文件；C-1/日志输出转义全部控制字符、不含绝对路径/主机名/个人路径。
- **离线 `network=deny` 的诚实分层（M-8 / M-9）**：内置工具默认带离线/禁更新 argv；`network_enforcement` 明确区分 **`kernel_enforced`**（如 Linux 有权限时 netns `unshare -n` 隔离；无权限创建 netns 不得伪报）与 **`policy_only`**（契约约束 + 离线参数 + 无代理环境变量）。**禁止把 `policy_only` 宣传为“沙箱保证零联网”**。**C-5 契约 `constraints.network` 仅允许 `deny`/`allow`（写 `policy_only` 会触发 schema 拒绝 exit 64）；`policy_only`/`kernel_enforced` 仅是执行侧 `network_enforcement` 标签。** `policy_only` 下无内核网络观测，不能保证 100% 捕获所有联网外发，`E-C5-NET` 结论按此能力边界诚实解释（仅对可观测到的联网迹象或命令自报记录判定并标 `unverified`，未验证改动不留工作区）。

**外部结果进入 `--write` 验证链的逐类裁定（T-A5 定稿，M-9）**（前提：进程树整组回收、RSS/超时、env secret 剥离、路径/Shadow Tree 隔离、工具版本与 sha256 钉死、原生平台验证均达标；任一不达标仍按 D-12/E-09-4 降 `read-scan` 或仅 `report_import`）：

| 外部结果类型与用途 | `kernel_enforced` | `network_enforcement: policy_only`（仅网络无内核隔离，其余达标） | 裁定说明 |
|---|---|---|---|
| 外部 `scan`/`plan` 发现与 patch 提案用于生成 `--write` 候选（已显式授权该适配器） | 允许（须过 `verified-auto` 白名单与 scope 检查） | 允许（同样限 `verified-auto` 白名单模板 + Shadow Tree/回收 diff + scope/G1 预检；报告如实标 `network_enforcement: "policy_only"`） | 提议与裁判分离：外部工具只提议“改哪”，不担任裁判；非白名单建议只进 `plan-only`/`needs_confirm` |
| 外部工具自报的耗时/CPU/RSS/IO/启动数字作为 `keep` 的 `measured` 证据 | **不允许**（标 `imported` 参考） | **不允许**（标 `imported` 参考） | 非主进程独占窗采样，标 `measured` 属证据标签造假（QG12-A3 红线） |
| 主进程亲自采集的性能/资源物理指标作为 `keep` 的 `measured` 证据 | 允许（独占窗、n≥3 中位数+MAD、过 D-08 门） | 允许（同样须主进程独占窗实测且过 D-08 门），但 C-10/报告必须并列标注 `network_enforcement: "policy_only"`，**对外不得宣称“内核断网沙箱内实测”**；发现明确联网迹象按 C-5 `E-C5-NET` 判 `unverified` 并 revert | 主进程物理测量真实有效；网络标签诚实披露 |
| 外部安全工具结果作为 `keep` 的“安全无回归 / 安全已验证”证据 | **不作唯一证据**（仅标 `imported` 参考；安全 keep 须内置离线规则断言 + G 门） | **明确不接受** | 安全 keep 判据落在 Xfast 内置、零网络代码、确定性离线安全断言 + G1 等价/测试；内置未覆盖的安全项标 `unverified` 且不因此 `keep` 安全类自动修复 |
- **最小权限子进程 env**：外部适配器（C-8/BYO/可选包）用严格白名单 env（受限 `PATH`、`0700` 隔离临时 `HOME`、`TMPDIR`/`TMP`/`TEMP` 指向 run_tmp、`LC_ALL=C`、`TZ=UTC`、`DO_NOT_TRACK=1`），默认剥离所有 `*TOKEN*`/`*SECRET*`/`*PASSWORD*`/`*PRIVATE_KEY*`/`AWS_*`/`GITHUB_*`/`SSH_AUTH_SOCK` 等敏感变量；**C-5 `commands`（用户自己的 build/test/bench）属于用户声明的信任域**，按 C-5 `env` 既有语义执行（报告记注入项数），不被适配器白名单破坏——两者严格分离。
- **并行边界（守内存与测量真实性）**：内置扫描与模型推理可并行（`min(cores,4)`、150/170/180 MB RSS 降级阶梯）；外部只读子进程全局并发受统一信号量 `min(cores,4)` 约束（不是每个工具各开 4 个，单工具实例 ≤2，CPU 密集默认 1），聚合 RSS 上限默认 `min(1 GiB, 契约 memory_mb×50%)`（未给 `memory_mb` 时取物理内存 25% 与 1 GiB 较小者）；真实工作区落盘、批次 `build/test`、`bench`/资源复测**全部严格串行**（测量窗内 Xfast 不跑任何其他子进程）。

---

## 3. 版本路线细则与门禁体系（无具体日期）

### 3.1 门禁总表与生效节奏（只叠加、不放宽）

| 门禁 | 状态与会签要求 | 覆盖内容（产品口径摘要） | 生效 / 转阻断节点 | 失败处置 |
|---|---|---|---|---|
| QG1–QG7 | 已生效（`spec/quality-gates.md`） | C-1/C-4 契约与逐字节确定、规则 recall/precision/黄金、产物、离线 `unshare -n`、体积 ≤8,388,608 B 与 UPX ≤80%、许可合规、诚实口径 | 全阶段 | 按既有规则阻断；D1–D4 降级路径不改 |
| QG8–QG11（CR-010 提案） | draft 未生效；QG9/10/11 判据列 B2 **待 PM + 测试会签** | C-5 VR1–VR7 反例门、T0–T3 档位义务、parity/workers=1 vs 8 一致性、V9b 真实向量重算 | 0.8.x 完成 B2 会签后按批准版本并入阻断；未会签前自测须标 draft，**不得当发布硬证据宣称已过** | 新旧冲突旧门优先，新门记 BLOCKED 而非 PASS |
| **QG12（提议，资源门）** | 需产品 + 测试 + 架构会签 | A1 全工具压力下宿主 RSS≤180 MB/冷启动/体积；A2 5 类资源非回归与噪声中性样本判定正确；A3 无测量不报收益、不把 `null` 写 0；A4 子进程并发/RSS/解压上限；A5 正常/超时/中断/恢复四场景退出零残留 | 0.9 起进 CI（早期可告警记录），**0.9 RC 前会签并全部转阻断** | 门禁红阻断；外部工具抖动只能将该工具从 `verified-auto` 降为 `read-scan` 并在范围表说明，不删抖动 fixture |
| **QG13（提议，工作流与事务门）** | 需产品 + 测试 + 架构会签 | 状态机合法迁移与 journal 恢复；严格 dry-run 目标目录 0 字节/文件/mtime 变动（不留 `.xfast`）；故障注入矩阵回滚 sha256 100% 回 `pre_tree_hash`（含预存脏工作区、未跟踪文件保护、外部并发修改拒覆盖）；确定性 bisect；`rollback_failed` 恒 exit 7；模型建议被 G 门否决时服从 G 门 | **0.9 开放任何 `--write` 前必须全绿转阻断**（硬前置，不允许“先开写后补门”） | 非预期残留、覆盖用户文件或回滚失败报 exit 0 → 阻断并关闭写功能开关退回只读 `plan-only` |
| **QG14（提议，适配器与供应链门）** | 需产品 + 测试 + 架构会签，并作为安全审计必附证据 | C-8/C-9 正反例与 `proto` 串线拒绝；argv 无 shell 注入、env secret 剥离、金丝雀秘密 0 泄漏；包验签/哈希/Zip-Slip/解压炸弹/symlink 拒装与吊销 denylist；许可/SBOM 完整与 rattle 零外带；netns lane 下 `kernel_enforced` 离线测试 | 0.9 起进 CI，**0.9 RC 前会签并全部转阻断**；0.9 外部进程适配器开启前预审通过 | 未验签/哈希不符却执行第三方代码 = 直接阻断发布（按 P0/P1 级事故处置） |

### 3.2 0.8.x 收尾退出判据（详表，合并 E-08 与产品出口）

| 判据 ID | 通过标准（阈值不动） | 验证证据 | 当前状态 |
|---|---|---|---|
| E-08-1 契约与冻结 | C-1–C-4 冻结哈希与 freeze-record 一致；CR-012 双签+用户追签闭合；C-1 键忽略规则澄清 CR 与 B1/B2 会签完成；C-5 B3 冻结、VR1–VR7 实现（D-1 清零）且反例全拒、D-2 按 §0.3 D-09 裁定写入契约文案 | `sha256sum -c`、`cr-log.md`、签字单、`unshare -n` 下 VR 正反 fixture 报告 | 未达成（CR-012 缺 2 签、VR 未实现、C-5 draft） |
| E-08-2 核心闭环与既有门 | QG1–QG7 全绿（recall ≥0.90 / precision ≥0.95、gate ≥60%、误改 ≤2%、离线/许可/诚实全过）；`analyze`/`apply`/`verify` 真实可用，规则覆盖与模型形态（完整 `.xfd` 森林或规则链）如实写 RELEASE | `quality-gates.md` 原始日志与 fixture 对账 | 未达成（r4 无 apply/verify，HOLD 包 `analyze` exit 5） |
| E-08-3 写入与回滚安全 | `apply` 默认 dry-run 0 写入；单独 `--write` exit 2；干净与**预置脏工作区** fixture 在写入中 kill、bench 超阈、模拟磁盘满后恢复文件 sha256 与运行前一致（不用 `git reset`） | 故障注入脚本与全树 sha256 清单 diff 为空的证据 | 未达成 |
| E-08-4 体积与预算实测 | slim ≤8,388,608 B（UPX ≤原始 80%）、冷启动 Win/Linux ≤250 ms（macOS ≤150 ms 若有原生环境）、RSS ≤180 MB、T1 ≤60 s（T0 ≤15 s）在 **2C4G SATA 参考机**实测通过 | 7 次中位数脚本、`time -v` 或平台等价 RSS 记录、UPX 版本与前后体积记录 | 沙箱读数有（244 KB / 16.3 ms），**2C4G 参考真机 BLOCKED** |
| E-08-5 安全与公开供应链 | 独立安全审计复审 **P0=0 且 P1=0**（收紧裁决 D-11）；**P1-03 实际关闭**：公开可验证源码/构建来源（公开仓库 CI 或 CR-011 获批 origin）+ `SHA256SUMS`/安装包离线可验证数字签名（公钥指纹公开；Windows Authenticode 尽力推进，未签须明示）；CR-011 若在 origin 路径须获批并落地不可变路径/`index.json`/墓碑撤回演练 | 安全审计放行报告、签名验证日志、撤回演练记录 | **P1-03 OPEN，阻断公开发布** |
| E-08-6 平台矩阵诚实 | 原生 Linux + **原生 Windows（非 Wine）**通过；macOS 若仍无原生环境，RELEASE 范围表显式标 `macOS: 未验证/BLOCKED` 且不作为已认证平台宣传（alpha/beta 可发受限平台资产但不得写 PASS） | 原生 runner 原始日志与归档哈希 | 原生 Windows 与 macOS BLOCKED |

> 0.8.x 收尾对 alpha.0 本身的交代：alpha.0（r4 或当前 HOLD 版）要么在解除上述对应阻断后按真实版本发布，要么书面终止并保留本地/墓碑记录后推进后续 0.8 beta/正式版本；**不得把 HOLD 包悄悄改标签充正式版**。

### 3.3 0.9 过渡范围与退出判据

**0.9 子阶段切分（承接原产品路线，与架构 0.9 范围合并）**：
- **0.9.0（只读三域 + Interlock dry-run）**：C-5 `toolbox` 等可选字段随 B3/后续 CR 定稿（`allow_packs` 默认空、`primary_goal` 可选；不再另设平行 `orchestrator` 顶层对象，避免配置面重复——复核 §2.1(c) 终稿为 `toolbox`）；`sys.*`/`sec.*`/`tool.*` 进 `facts-v1` 注册表（不改 `facts-v0` 45 键语义，presence bit 区分未采集与 0；`sys.cpu_ms` 等 2 段数值键进 `metrics`/`budgets`，写入 C-1 `evidence.fact` 的事实/规则标识须满足 3–5 段约束，见附录 E.2）；SARIF 子集 + CycloneDX + 锁文件解析上线；目标 5 类资源测量器可用；安全首批静态规则 + 秘密脱敏金丝雀 + 离线公告快照元数据上线；Interlock 完整状态机跑通但**仅开放 dry-run**（默认不启动验证子进程）。
- **0.9.x（白名单受控写 + BYO/可选包）**：QG12/13/14 全绿会签转阻断后开放 `--write`（仅限内置 `verified-auto` 白名单模板起步，外部工具产物在平台未过对应隔离门前不自动写）；C-8/C-9 在 **0.9 RC 前达 frozen**；开放 BYO（显式授权）与官方签名可选包（目标 2 个：1 资源测量类 + 1 静态分析/安全类，未过许可/安全预审可减为 1 个并如实标范围）；安全修复模板未过白名单双签则 0.9 保持只读（1.0 亦允许安全主线只读交付并写明，见 E-10-3）。

| 判据 ID | 通过标准（合并 E-09 与产品指标） | 验证证据 | 失败处置 |
|---|---|---|---|
| E-09-1 契约冻结与 golden 零漂移 | C-8/C-9 frozen 并登记 freeze-record；C-5 B3 版本自洽；C-2 `domain`/冲突组 CR 与 C-1 可选 `workflow`/`models[]` MINOR CR 完成联署；未启用一键时 C-1 输出与 0.8.x golden **逐字节一致** | freeze-record 哈希核对、CI golden diff 为空、C-8/9 反例（`proto` 串线、`..`、超长帧、未声明 cmd）100% 拒 | 默认输出路径回退，新可选字段保持省略 |
| E-09-2 门禁转阻断 | QG1–7 全绿；已会签 QG8–11 转阻断；**QG12/13/14 会签完成并全部阻断全绿**（含回滚 exit 7 非零门） | `unshare -n` CI 全量门禁日志与 QG12/13/14 原始报告 | 外部工具不稳降回 `read-scan`/`report_import`，不删 fixture |
| E-09-3 计划确定性 | 同 fixture/契约/包集下 `workers=1/4/8` 的 scan+plan（action 列表、顺序、DAG、批次、`decision_path`、trace）字节一致；连续 10 次计划哈希 100% 相同 | 剥离测量波动字段后的计划本体 sha256 列表 | 定位非确定源（map 遍历/完成序/浮点 tie-break）修复重测 |
| E-09-4 子进程与脱敏隔离 | 超时杀整组（含 fork 孙进程）零残留；RSS/输出字节超限杀进程并降级；env 秘密剥离金丝雀 0 泄漏；退出后目标机后台残留 = 0 | Linux `unshare -n` 进程树测试 + Win/macOS 对应进程终止测试 | 杀不净孙进程 → **阻断外部适配器在 `--write` 启用（仅允许纯离线 `report_import`）** |
| E-09-5 原生平台矩阵 | Linux 原生全绿；Windows 原生通过 C-8 进程管理、路径/ADS/symlink 拒绝与回滚；macOS 通过冷启动 ≤150 ms、ad-hoc 签名可执行与进程回收测试 | 原生 runner 日志 + Windows ADS/大小写/junction、macOS `codesign -vv` PoC 记录 | 无原生环境则该平台标 `BLOCKED/未验证`，且该平台一键 `--write` 默认禁用 |
| E-09-6 安全审计 | 0.9 发布（及对外启用 `--write`）前完成针对 C-8/C-9/工作流写入的独立安全审计，**P0=0 且 P1=0**（与 D-11 完全对齐：**开发机内部自测不受发布门禁约束；任何离开开发团队受控环境的发布包（含内部预发布）或对外启用的 `--write` 均要求 P0=0 且 P1=0**，删除原括号内的内部预发布豁免口子，M-12 主动加严） | 独立审计报告与 P1 复测闭环表 | P0/P1 未清零 → 0.9 只发只读版（关闭 `--write` 并在 RELEASE 明示）或延后 |

### 3.4 1.0 GA 入口与退出判据（RC → GA，RC 期功能冻结）

**入口条件**：0.9 退出判据 E-09-1…6 全达成且经测试独立复验；1.0 In/Out 范围表、正式支持包/BYO/导入清单签字冻结；官方包候选与验签/安全审计窗口锁定；目标平台原生 runner 与 2C4G SATA 参考真机落实（或有正式批准的范围/基线调整文件，**不得偷换高配机冒充 2C4G**）。RC 期间禁止新增规则域、外部适配器或语料源，只修缺陷与补证据。

| 判据 ID | 通过标准（合并 E-10 与 §4 指标） | 验证证据 / 硬边界 |
|---|---|---|
| E-10-1 契约全 frozen | C-1–C-5、（使用的 C-6/C-7）、C-8、C-9、C-10 全部 `frozen` 且登记 freeze-record（C-7 若限定 rattle 专用须在记录写明适用边界）；CI 正式门禁只消费 frozen 契约 | 哈希核对 0 mismatch；**不允许带 draft 契约发 1.0 GA** |
| E-10-2 门禁连续全绿 | QG1–7 + 已并入 QG8–11 + **QG12–14** 在目标矩阵**全绿阻断模式**下连续 3 次全量流水线通过（重跑必须留痕且不改 fixture） | 3 次完整 CI/参考机原始日志与归档 SHA256SUMS |
| E-10-3 三主线证据闭环 | 每个宣称交付主线至少在参考项目集给出 ≥1 组可复现 `measured` 前后对比证据（或如实声明“该主线只读发现不宣称收益”）；每个 `verified-auto` 模板均有 G1–G4 / 资源非回归 / 安全门 fixture 证据；未测指标为 `unknown` 且不计入收益 | 参考项目 benchmark 原始结果、MAD 噪声带表、模板白名单 ↔ 证据编号清单；**PM 卖点清单必须与此表逐项一致**（安全允许只读交付并写明） |
| E-10-4 工作流混沌与回滚 | ≥20 个覆盖三主线冲突、外部工具超时、bench 噪声反弹、磁盘满、进程崩溃恢复的混沌场景全部按失败语义矩阵收敛；无外部并发修改时回滚后 `post_rollback_tree_hash == pre_tree_hash`；外部并发修改 100% 拒覆盖并保留现场；`rollback_failed` 从不返回 0；dry-run 目标目录 0 文件变动 | 混沌矩阵报告（退出码、journal 哈希链、树哈希、C-10 报告）；任一文件被误删/误覆盖即 P1 级阻断 |
| E-10-5 宿主预算与墙钟 | 集成全部内置适配器/策略后 slim ≤8,388,608 B（standard 若交付 ≤29,360,128 B）、冷启动 Win/Linux ≤250 ms / macOS ≤150 ms、宿主 RSS ≤180 MB、T1 ≤60 s 实测达标；一键端到端遵守 C-5 `budget_wall_s`（默认 600 s、上限 7200 s），超预算 `partial` 收敛 | **2C4G SATA 参考真机实测记录**（CPU/内存/盘型号/内核版本）；当前状态 **BLOCKED**，发布前必须实测补齐或书面变更参考基线并明示 |
| E-10-6 原生平台认证 | 官网/RELEASE 标“支持”的平台全部通过原生 CI 与安装/验签/回滚冒烟（禁 Wine 冒充）；未过原生验证平台只能标“未认证/实验性” | 原生 macOS（注明 arm64/x86_64）、原生 Windows、Linux musl 日志；macOS 当前未验证须解决 runner 或降级宣传口径 |
| E-10-7 安全审计 GA 放行 | 1.0 完整候选包（含全部计划随附/上架官方可选包）独立安全审计 **P0 = 0 且 P1 = 0**（含 P1-03 已实际关闭）；P2/P3 有编号与计划；许可（无 GPL/AGPL 等污染官方包、无 rattle/antt 外带、NOTICE 完整含 Provenance 核对）与 SBOM 通过 | 安全审计员正式放行文档 + SBOM/`licenses` 校验日志 + 离线签名验证演示（公钥指纹公开可查） |
| E-10-8 代号/范围/文档定稿 | 文档与 schema 无架构稿占位代号残留（历史变更记录除外）；`Interlock`、`xfast optimize`/`xfast rollback`、退出码 6/7（CR 后）、C-1 可选字段均冻结；RELEASE 范围表（含不做什么与未交付项）经 PM 签字。**范围与会签口径规则**：RELEASE 范围表与会签纪要必须明确写明——当前只实现“**单轮计划内分批验证并保留通过验证的改进批次**”，**多轮重扫描爬山未纳入当版承诺**；在对应范围 CR 正式立项前，对外文案不得宣称“反复迭代至收敛”或“模型自动爬山进化”（§5.2 同步约束） | 全文检索核对、CR 记录与 PM 签字记录 |

**阶段间不可绕过的因果链**：① C-5 VR1–VR7 与 `forbidden_paths` 不冻结落地 → 一键批量改写不能开；② C-8/C-9 不在 0.9 RC 前冻结 → 所有外部适配器在 1.0 前返工；③ QG12–14 未会签 → 不能作为 1.0 放行证据；④ 安全审计分两轮（0.9 RC 前工作流写入 + 协议包格式专项预审，1.0 RC 全量与包供应链复审），不留到最后一天突击。

---

## 4. 可验收指标（可测-门禁 / 可测-观测 / 愿景）

### 4.1 测量总则

1. **参考机与真实性**：基准为 2C4G / SATA SSD 参考机（**当前未实测认证，状态 BLOCKED**，相关门禁在参考机实测通过前一律标 BLOCKED，不引用 r4 沙箱 16.3 ms 等读数冒充认证）；另设 4C8G 对照机但不放宽基准门。样本 `samples ≥ 3`（建议 7）、`warmup ≥ 0`，统计取中位数 + MAD，禁均值。
2. **三类耗时分开披露**：`analyze_eval_ms`（内置模型/规则流水线，守 ≤60 s 门）、`external_tools_ms`（外部适配器耗时）、`workflow_wall_ms`（一键端到端含 verify，受 `budget_wall_s` 约束）。**禁止只报内置 60 s 却宣称“一键全流程 60 s”**。
3. **确定性边界**：`scan`/`plan`/dry-run 报告全文逐字节确定（同输入快照哈希）；`verify` 实测耗时/RSS/IO 样本值随运行波动，放报告测量分区并附样本哈希；golden 对全文确定性报告逐字节断言，对完整 apply+verify 断言门禁逻辑与固定假 bench 序列下的输出一致。

### 4.2 速度与宿主预算指标

| ID | 指标与测量方法 | 目标值 | 分类与门禁映射 |
|---|---|---|---|
| SP-1 | 10k 文件 T1 耗时（2C4G 参考机，3 次中位数） | ≤ 60 s | 可测-门禁（E-10-5） |
| SP-2 | T0/T2/T3 耗时与义务（10k 文件；XL 按两段式） | T0 ≤15 s 且 `patches=[]`；T2 ≤180 s；T3 ≤600 s 且零自动落盘；XL 段1 T0 ≤300 s、段2 ≤5% hot 子集；节点不超档位上限：**T1 ≤200k 为 `stats.nodes` 单次 run 全局累计展开节点预算**（跨分片确定性归并后统一扣减，超顶记 `pruned` 并 `partial`，确保 `workers=1/4/8` 字节一致；计入 QG9/B2 会签文本）；各模型池分配见 T-A1 终稿（90k/40k/30k/10k/20k/5k + 预留 5k，附录 E.1，M-13） | 可测-门禁（QG9 按会签范围） |
| SP-3 | 宿主冷启动、体积、推理与归并 | Win/Linux ≤250 ms（`analyze` 真实加载模型而非 `--version`）、macOS ≤150 ms；slim ≤8,388,608 B、standard（若有）≤29,360,128 B、UPX ≤原始 80%；单节点 <1 µs、归并 ≤3% | 可测-门禁（QG5、QG12-A1、E-10-5） |
| SP-4 | 规则质量、并行一致与 apply 质量 | A 级 recall ≥0.90 / precision ≥0.95；`workers=1 vs 8` 输出一致；apply gate ≥60%、误改率 ≤2% | 可测-门禁（QG2/QG10，不放宽） |
| SP-5 | 被优化项目速度收益可信度与幅度 | 带 bench fixture 集中：声称提速的 keep 项 100% 有 `measured` 证据且改善 > `2×MAD`（超噪声）；无 bench 声称性能改进违规 = 0。套件端到端墙钟中位降幅 ≥15% 为参考目标 | “零虚报 + 超噪声 keep”：**可测-门禁**；套件降幅 15%：**可测-观测**（单项目收益不设统一承诺） |

### 4.3 资源占用指标（对齐 D-08 裁决阈值）

| ID | 指标与测量方法 | 目标值 | 分类与门禁映射 |
|---|---|---|---|
| RS-1 | Xfast 自身资源护栏（全外部工具压力用例） | 宿主 RSS ≤180 MB；worker ≤`min(cores,4)`；外部单进程 RSS ≤512 MiB（超限杀并降级）、聚合 RSS ≤`min(1 GiB, 预算50%)`；临时目录总量 ≤1 GiB；冷启动与 slim 体积同 SP-3 | 可测-门禁（QG12-A1/A4） |
| RS-2 | Xfast 退出零后台残留 | 正常、超时杀、SIGINT 中断、SIGKILL 后重跑恢复四场景结束后后代进程数 = 0、常驻 daemon = 0 | 可测-门禁（QG12-A5，原生 Linux 必过硬门，Win/mac 须原生 runner 实测才可标 PASS） |
| RS-3 | 跨线非回归门（revert 规则行为验证） | 预置 5 类“劣化超上限”与“噪声内中性”各 1 fixture（共 10 例）：超 D-08 非回归上限的样本 **100% 判 revert**（CPU/wall >5%、RSS >`max(5%,16 MiB)`、启动 >`max(5%,50 ms)`、目录字节 >5%、后台进程非声明增加 >0），误 keep = 0 | 可测-门禁（QG12-A2） |
| RS-4 | 无测量不报收益与证据标签纯度 | 无采样/无 bench/平台不支持（`unknown`）时输出 `measured` 资源改善声明，或把 `null` 写成 0，或把外部工具自报数字标成 `measured` 的次数 = 0；安全结论误用物理 `measured` 标签而非 `verification_status` 的次数 = 0 | 可测-门禁（QG12-A3，M-9） |
| RS-5 | 目标项目资源收益可信度与幅度 | 标 `improved` 的 keep 项 100% 满足 D-08 最小效应 + `>2×MAD` 且跨线非回归全过；目标项目后台挂起 fixture（≥8 例）修复后进程按时自行退出比例 ≥80% | “声明 100% 达标”：**可测-门禁**；后台修复命中率 ≥80%（标准 fixture 集）：**可测-门禁**；磁盘目录降幅目标中位 ≥30%：**可测-观测**（不外推所有项目） |
| RS-V1 | “所有大型 monorepo 在 2C4G 都丝滑”“整机续航 +30%” | 受硬件与业务负载决定，不作验收口径 | **愿景** |

### 4.4 安全指标

| ID | 指标与测量方法 | 目标值 | 分类与门禁映射 |
|---|---|---|---|
| SE-1 | 独立安全审计放行 | 0.8.x 公开发布、0.9 任何离开发团队的发布包/对外写功能、1.0 GA（含全部官方包与供应链）：**P0=0 且 P1=0 且无 P1 书面豁免**（仅开发机内部自测不受此发布门禁约束；P1-03 实际关闭，M-12） | 可测-门禁（E-08-5、E-09-6、E-10-7） |
| SE-2 | 离线分层真实性 | `kernel_enforced` netns lane 断网全流程按 QG4 通过；`policy_only` 路径在报告中如实标 `policy_only`（误标 `kernel_enforced` 次数 = 0）；`network=deny` 下联网结论 `unverified` 且相关改动不 `kept` | 可测-门禁（QG4、QG14） |
| SE-3 | 路径/参数/包攻击负例防护 | 路径 `..`/symlink 逃逸/ADS/junction/`%2e%2e%2f` 编码穿越、超大/超深/重复键、argv 注入串、`proto` 串线、Zip-Slip/解压炸弹/包内 symlink、未验签或哈希不符包：**预期拒绝率 = 100%**，工作区外文件变化 = 0，未验签执行第三方代码 = 0 | 可测-门禁（QG8/QG14、E-09-4） |
| SE-4 | 秘密零泄漏与检测质量 | 金丝雀与秘密 fixture（≥10 类高置信格式 + 高熵非秘密负例）：stdout/stderr/报告/ledger/journal/debug dump 中秘密原文命中次数 = **0**（只写位置、变量名与 sha256 掩码前 8 位等指纹）；高置信规则 recall ≥0.90 / precision ≥0.95 | 可测-门禁（QG14 金丝雀 0 泄漏为合并红线） |
| SE-5 | 安全规则与离线公告匹配质量 | 安全静态规则标注 fixture precision ≥0.90 / recall ≥0.85（`verified-auto` 白名单子集 precision 目标 ≥0.98 且过全部 G 门与双签）；对已收录 CVE 且快照适用的锁文件 fixture 检出 recall ≥95%；报告展示快照日期与 `stale` 正确率 = 100% | 可测-门禁（限标准 fixture 与快照内条目口径；库外 CVE 漏报不判违约但禁称“无漏洞”） |
| SE-V1 | “通过扫描即证明无漏洞/合规”“实时掌握 0day” | 不可由离线静态工具兑现 | **愿景 / 非目标**（仅作免责声明引用） |

### 4.5 Interlock 工作流成功率与可回滚率指标

| ID | 指标定义（明确分母）与测量方法 | 目标值 | 分类与门禁映射 |
|---|---|---|---|
| WF-1 | **dry-run 确定性与零副作用**：≥30 个三线混合 fixture（S–L、git 与 `vcs=none`），默认 dry-run 连跑 3 次 + `workers=1/4` 对比 | 计划/报告逐字节一致率 = 100%；目标目录文件数、mtime 与源文件哈希变动 = 0（严格 QG13 口径） | 可测-门禁（QG13、E-09-3） |
| WF-2 | **计划内部合法率**：dry-run 产出的全部 `verified-auto` 批次 | diff 预检通过率 100%；越 `scope`/`forbidden_paths`/`allow_*` 的 patch = 0；同批未消解冲突 = 0；每批均带契约 `verify_cmd` 引用 | 可测-门禁（0.9.0 起） |
| WF-3 | **流程收敛率（Run completion）**：预算内或超预算运行的全部 run 中正常收敛（非死锁/未处理 panic）并产出结构化报告的占比 | 正常收敛率 = 100%；触 `budget_wall_s` 100% 在 **stderr 首行**输出 `PARTIAL result (…)` 且机读 `workflow.partial=true`/`workflow.coverage_pct` 给出覆盖率（stdout 纯 YAML）；`rollback_failed` 返回 exit 0 次数 = 0 | 可测-门禁（QG13、E-10-4）；预算充足 fixture 非预期 partial 率 ≤10% 为**可测-观测** |
| WF-4 | **有效优化闭环率（Verified yield）**：授权写测试中 `kept` 批次 / 进入执行的全部 `verified-auto` 批次 | 标准 fixture 矩阵上 **≥60%**（与既有 apply 门对齐，不虚报 99%）；被 revert 项留在最终树中的数量 = 0 | 可测-门禁（fixture 口径；真实用户项目 keep 分布作观测披露） |
| WF-5 | **回滚恢复成功率（无外部并发修改分母）**：所有已落盘但未通过验证的批次回滚 + 用户事后对已 `kept` 批次的撤销回滚（含第 k 批中途 `SIGKILL` 恢复），分母为未发生外部并发修改的回滚操作 | 恢复后内容与权限匹配目标快照哈希的成功率 = **100%**（回到 `pre_tree_hash` 或目标 run 前状态），残留临时文件 = 0 | 可测-门禁（QG13、E-10-4） |
| WF-6 | **外部并发修改保护正确率（单列分母，D-14）**：回滚前由测试脚本模拟用户/外部进程修改 Xfast 已写文件 | 拒绝覆盖该文件 = 100%、保留现场与备份 = 100%、正确返回 `rollback_failed` / exit `7` = **100%**（绝不静默覆盖，也绝不伪装 exit 0） | 可测-门禁（QG13、E-10-4） |
| WF-7 | **冲突显式率与降级可用率**：预置 ≥15 对跨线冲突 fixture；清空 PATH 中可选外部工具跑 dry-run | 已知冲突在 `suppressed` 分组（带 `overruled_by`）或冲突原因标注覆盖率 = 100%，静默丢弃 = 0；无外部工具时核心内置模型计划完成率 = 100%、不联网下载、外部工具缺失原因码标注 = 100% | 可测-门禁（0.9 起） |
| WF-V1 | “一键修好任意项目 100% 问题且永不需要人看” | 违背封闭语料与软件多样性 | **愿景**（永不进 GA 门禁与首页承诺） |

---

## 5. 对外口径与发布诚实规则

### 5.1 当前标准口径（2027-01-01，alpha HOLD 解除前）

> Xfast 当前没有任何已正式发布的版本。`v0.8.0-alpha.0`（r4 候选）处于 `NOT RELEASED / HOLD` 状态，未建仓、未打 tag、未上传资产；现有构建仅用于内部链路演练与契约核对，尚未提供公开的 `apply`/`verify` 闭环。`v0.8.0-beta.0` 未发布。Xfast 1.0 是“速度、系统资源占用与安全三线开发优化工具箱”的产品与架构计划，正式一键工作流代号为 Interlock，尚未进入交付承诺。

### 5.2 三条关系、四轨展示与模型口径

1. **“支持工具/项目”分栏展示，不用单一膨胀总数**（D-06）：README/官网支持矩阵固定分四栏——**内置模型/表直接判定**、**报告导入格式（含经 fixture 验证的兼容报告来源子表）**、**BYO 本机工具（需自行安装并显式开启）**、**官方签名可选包**。每栏标四级自动化标签（`import-only`/`read-scan`/`plan-only`/`verified-auto`）与实际规则条数；“实验性（experimental）”项单列。
2. **模型知识来源口径更新**（因加入资源与安全语料，原“知识全部来自 7 份性能文档”不再成立）：统一表述为——“Xfast 的判定模型是由专家规则编译、在标注语料上校准的决策树/森林，不使用 LLM。规则知识来自随版本锁定 commit 与哈希的性能、资源与安全语料，可通过 `xfast model verify` 核对模型与语料绑定，并离线查看规则清单与许可声明。”
3. **网络隔离与安全表述**：只在 `kernel_enforced` lane 说“内核网络命名空间隔离下验证无网络访问”；在 `policy_only` 平台说“默认离线参数与策略约束，未启用内核级网络沙箱”，绝不写“绝对断网沙箱”。安全扫描统一加一句：“结果为离线基线检查，不替代渗透测试，也不保证覆盖全部漏洞；离线漏洞库截至日期见报告 `advisory_snapshot`。”
4. **“一键”话术**：对外标准句为 **“一键生成可核对的优化计划，确认后带自动回滚保护分批落盘”**（英文：`One command to plan; explicit, rollback-protected apply.`）。禁止写“一键无感修好全部代码”“AI 自动保证优化有效”。当前仅承诺单轮计划内分批验证与保留（E-10-8），在对应范围 CR 立项前同样禁止宣称“反复迭代至收敛”或“模型自动爬山进化”。

| 阶段 | 可以说（有证据前提） | 禁止说 |
|---|---|---|
| 现在（规划期） | “0.8 设计文档已冻结，alpha 候选处于 HOLD；1.0 产品与架构已完成合并评审稿” | “1.0 设计 v1.0 已签字冻结产品”“beta.0 已发布”“1.0 已内测” |
| 0.8.x 收尾后 | 按实际版本号、实测接线规则与平台证据描述速度闭环（如“支持 N 条性能规则、T1 档位”） | “已具备完整资源治理或安全加固能力”（未交付前） |
| 0.9 发布后 | “支持三域只读规则 X 条、Y 种导入格式、Interlock 一键体检（默认 dry-run）及白名单受控写入” | “全自动安全加固与漏洞修复”“支持全部主流扫描器” |
| 1.0 GA 后 | “离线单文件三线开发优化工具箱；非 LLM 决策树适配核心；Interlock 默认 dry-run、显式双旗标写入、精确回滚；官方签名包 N 个（单列）/ BYO 适配 M 个（单列）/ 导入格式 K 种（单列）” | “零漏洞保证”“100% 自动优化成功”“全平台实测通过”（若 macOS/原生 Windows 未认证） |

安全审计对外表述：未审写未审；已审写明审计覆盖 commit、版本、范围、日期与 P0/P1 闭环状态及问题单链接/编号；永不写“通过审计即绝对安全”。

---

## 附录 A：对架构 P-1…P-5 的逐条产品裁决与理由

> 本节逐条回应架构稿 §8 与用户在合并任务中点名的问题；结论已同步反映在 §0.3 与正文对应章节。凡涉及契约字段、CLI 旗标、退出码、门禁判据的变更，一律标注走 CR/会签后生效。

### A-P1 “一键”是否默认 dry-run、双钥匙与代号/动词

- **裁决 1（默认 dry-run）**：接受“一键 = 一键生成可执行优化计划，落盘需显式双钥匙”。`xfast optimize` 不带 `--write` 默认 dry-run；并且比架构 §3.3“默认可选跑 baseline bench”更严一步：**默认不启动外部 `build/test/bench` 子进程**（纯静态 scan/plan），仅在显式 **`--measure-baseline`** 旗标后才在隔离 run_tmp 中执行测量；`run_tmp` 默认在目标根外的系统私有临时目录（`0700`）或由 `--state-dir` 指向非目标路径（M-2）。
  - 理由：架构 QG13 要求严格 dry-run 连 mtime 与目标目录文件数都 0 变动，而外部 `bench`/`build` 会写缓存目录；把“跑测量”设为显式选项可同时满足零副作用承诺与需要基线数字的用户。
- **裁决 2（双钥匙）**：保留 `--write` + `--revert-on-fail` 双旗标，缺一 exit 2；**不批准单一旗标别名**，也严禁 `--yes`/`--force` 绕过（ADR-012 红线）。
  - 理由：两个旗标分别表达“我要写”和“我授权失败时自动回滚”，语义不可合并含糊；取消别名可避免文档出现两套等价写法。
- **裁决 3（官方代号）**：定为 **`Interlock`**。含义为工业/铁路“联锁”：进路与条件确认安全才解锁，异常即联锁保持。理由：词义承载可验证与回滚的差异化承诺，不用 Magic/AutoPilot 等俗词，避开 Conductor/Cadence 等知名工作流引擎重名；作功能代号与品牌，不作二进制名或商标。
- **裁决 4（CLI 动词）**：在 `xfast run` 与 `xfast optimize` 中选 **`xfast optimize`**，回滚固定 **`xfast rollback`**；采纳架构“新增独立动词、不改 `analyze/plan/apply/verify` 四动词既有语义”的建议。
  - 理由：`xfast run` 与 `npm run`/`cargo run` 语义撞车，容易被误读为“运行项目程序”；`optimize` 直接表达优化编排。保留四动词可保护 0.8 脚本兼容与 C-1 `run.mode` 封闭枚举；`run.mode` 映射已定稿为 dry-run `"plan"` / 写入 `"apply"`（M-3），CLI 旗标与可选 `workflow` 走 CR `[CR]`。
- **对原稿的调整**：原产品计划曾建议“无契约 `--write` 拒绝（exit 2 或同等语义）”，统一为无契约走 C-5 契约闸 `E-C5-09` exit 66（见 D-09），而缺 `--revert-on-fail` 仍属用法错误 exit 2，两者错误码不混用。

### A-P2 官方可选包数量、计数口径、生态顺序与离线公告库

- **裁决 1（四轨制与官方包数量）**：采纳架构四轨聚合（内置表驱动 / `report_import` / BYO / 官方签名可选包），但官方签名可选包数量比架构建议的 3–6 个收紧：**0.9 目标 2 个（许可/安全预审不过可减为 1 个并写明）；1.0 GA 承诺基线 3 个、发布目标 4 个、硬上限 5 个**；坚持**一工具一包**。外部进程工具（BYO + 官方包工具按 `tool.name` 去重）0.9 ≤3 种、1.0 GA ≤8 种。
  - **两条优先约束（M-4）**：① 官方包数量承诺服从 D-11 安全剔除优先级——任一包因未闭合 P1 被剔除时，当版官方包承诺/披露数以实际通过审计数为准并在 RELEASE 写明（按缩减范围处理），绝不放宽 P1=0（例如基线 3 个中有 1 个带 P1 未关，则当版按 2 个披露并注明 1 个被剔除，不为了凑 3 个带病发布）；② 外部进程工具 ≤3 / ≤8 仅计正式支持矩阵条目，超出配额的 BYO 条目只能标 `experimental` 单列（同样受启用授权与安全门约束）或不列入当版。
  - 理由：原产品计划只提“外部 CLI ≤3”，未区分“调用户本机工具（BYO）”与“官方打包再分发二进制（签名包）”。后者多一层跨平台编译、许可证再分发审查、SBOM、安全审计与撤回运维负担；四轨分治能把广度交给报告导入与 BYO，把官方重承诺控制在可验证的小清单。
- **裁决 2（数量与计数口径）**：不设混合“支持工具总数”头条数字，固定三行分列：**官方签名可选包 N 个 / BYO 适配 M 个 / 导入格式 K 种**。
  - 官方包：1 包计 1 个，不得把多工具捆绑包拆算或把同一工具的 3 个平台构建算成 3 个工具。
  - BYO：按第三方工具唯一标识 `tool.name` 去重；与官方包工具同名时在两栏各自标明属性，但“外部进程工具去重总数”不重复计。
  - 导入格式：SARIF 2.1.0 整体计 1 种格式，不因有 20 个工具能输出 SARIF 就算 20 个支持工具；具体第三方工具名只在“经 fixture 验证的兼容报告来源”附表中列出，不进 N 或 M。
  - 支持项目/生态：按跑通黄金 fixture 的语言栈/项目结构类型计数并标四级自动化标签；Monorepo 不单独算一种生态，支持边界按 §1.5 第 9 条写明。
  - 理由：直接落实原产品计划“三件套才进主支持表”的反清单原则，也回应架构 P-2 希望避免把 (a) 框架可扩展与 (b) 官方维护分发混为一谈的问题。
- **裁决 3（生态优先级）**：Node/Web 工具链 → Python 工具链 → Rust/Go 等的**配置与工具链事实/外部报告导入**。明确否决把“Rust/Go 工具”扩展为 1.0 新增代码级 L2 规则栈的承诺（保留原产品计划“不扩新语言代码栈”边界，避免 C-5/C-2 `language`/`stack` 词表裂缝未修前规则误判）。
- **裁决 4（离线漏洞公告库是否必交付）**：**离线公告库匹配机制（格式、版本区间匹配、快照日期/`stale` 展示、随签名版本或签名包更新）为 1.0 必交付能力；公告条目覆盖规模与更新频率不作为硬承诺**，首发基线条目数以实测公布。若 GA 前公告许可/运营流程未通过评审，按架构 R-8 退路降级为“静态规则 + 报告导入”主打，内置公告匹配标 `experimental` 并撤出主卖点。
  - 理由：比完全降级为“尽力而为”更给用户确定性（内网用户确实需要不联网查锁文件的能力），同时把不可控的外部情报更新量排除在 GA 违约风险外。
- **裁决 5（单包资源上限确认）**：架构 §2.4 留 PM/构建确认的包预检默认值全部确认采纳（D-16）。

### A-P3 资源阈值是否作为承诺

- **裁决**：**把“阈值规则”作为产品对外行为承诺（进 QG12 与契约门禁，冻结后只严不松），不把“每个项目都能达到某降幅”作为承诺。**
- **非回归 revert 门（超过即 revert/unsafe）**：
  - 墙钟/bench 与 CPU 时间：相对劣化 `> 5%`（即 `regression_budget_pct` 默认值，沿用 C-5 §2.4 字面“劣化超过它即判 unsafe”）。
  - 峰值 RSS：增幅 `> max(基线 × 5%, 16 MiB)`。
  - 启动时间：劣化 `> max(基线 × 5%, 50 ms)`。
  - 磁盘：目录字节膨胀 `> 5%`（契约可收紧）；OS IO 字节可测时劣化 `> 5%` 判 revert，不可测标 `unknown` 不判 IO 回归也不报 IO 收益。
  - 后台：非声明常驻的后台进程数增加 `> 0` 即拦截；Xfast 自身残留进程 `= 0` 硬门。
- **“有效改进”可宣称门（未达则记中性/不标 `improved`，且因 `--revert-on-fail` 中性批次回滚不留工作区）**：必须 `measured` 同机实测 + 改善幅度 `> 2×MAD` 且达到最小效应：CPU ≥3%、峰值 RSS ≥5% 且绝对减少 ≥16 MiB、产物目录字节 ≥5% 且 ≥64 KiB（IO 字节 ≥5% 且 >`2×MAD`）、启动 ≥10% 且 ≥50 ms、速度 wall time 超 `2×MAD` 噪声带。`imported`/`estimated` 只带标签展示，不进已验证收益汇总。
- **理由（同时裁决架构文档内部文字歧义）**：架构 §4.3.2 在 CPU 与 RSS 单元格内保留了多段犹豫推导（“超 5% 即 revert”与“`max(5%,16MiB,2×MAD)`”并列），P-3 摘要又写“回退 >5%（且超噪声带）”。若 revert 门加上“且超 `2×MAD`”，高方差机器上 `2×MAD` 很大时会**放松** C-5 已定的 5% 回归线，违反“只严不松”。因此裁决：**revert 上限用简洁的相对/绝对地板公式（不加 2×MAD 豁免放松）；`2×MAD` 只用于“是否够格宣称有效改进”这一更严的门槛**——逻辑清晰、抗噪方向单一（宁可中性回滚，不把抖动当收益）。测量能力受平台限制时按 `capabilities` 如实标 `unknown`/`unavailable`，Windows/macOS 未原生验证项不作已认证承诺。

### A-P4 无契约模式（D-2）与非 strict `partial` 退出码

- **裁决 1（无契约只读放行、写入 fail-closed，一键计划也 fail-closed）**：
  - `xfast analyze` / 纯只读静态扫描：**允许无契约继续跑**（保留 0.8 裸跑体验），但必须显式标注契约缺失与降级状态；只输出静态结构性发现，**不输出 `safe=true`/`verified-auto` 可应用 patch、不执行外部适配器或测试/bench 子进程、不声称性能或资源收益**。
  - **无契约 `analyze` 的 C-1 精确落法（T-A3 终稿，M-6）**：不改 C-1 字节、不扩 `degraded_reason` 封闭枚举、不塞降级伪值进 `metrics`。输出 `capabilities` 为 `analysis: "partial"`、`measurement: "unavailable"`、`degraded_reason: "no_runtime_metrics_imported"`；`findings[].patch` 一律 `null`（保守建议若给也须 `safe: false`，统一 `null` 最稳妥），`findings[].advisory: true`（C-1 已有可选布尔字段，标明仅参考），`verdict.keep: []`、`verdict.revert: []`（`verdict.ledger` 填合法 `.yaml` 结尾相对字符串但不实际写文件），`summary.estimated_total_gain: "none"`，`metrics: {}`，`budgets: []`（或 `observed: null, status: "unknown"`），`run.mode: "analyze"`。退出码默认 `0`（`--fail-on` 命中阈值则 `1`）。stderr 打固定单行纯 ASCII 告警（含码 `W-C5-NO-CONTRACT` 与 `read-only static analysis without contract; patches and verification disabled`，无 TTY 不加颜色码）；精确原因码 `contract_missing` 放 C-10 `contract_status: "missing"`/`degraded_reasons`（C-10 仅显式导出时生成，不为 `analyze` 在目标目录建文件），或随 C-1 MINOR CR 放默认省略的可选 `workflow.contract_status`（CI 可配 flag 开启，旧 golden 零影响）；绝不扩 `degraded_reason` 第 5 值（S 级起步且破坏下游穷尽 match）。
  - `xfast optimize`（**包括默认 dry-run 计划阶段**）与一切 `--write`：**必须有可定位的有效 C-5 契约，缺失即 fail-closed exit 66（E-C5-09）**；显式 `--contract`/`XFAST_CONTRACT` 路径缺失不回退铁律不变。
  - 理由：架构内部 §3.5 写“1.0 一键命令 fail-closed”而 P-4 建议“纯只读 `analyze`/`scan` 放行”存在边界交叉。`xfast optimize` 的核心产物是按 `scope`/`forbidden_paths`/`allow_*` 裁剪的可执行计划；没有契约，计划里的禁区与验证命令都是猜的，给用户看“可安全执行计划”本身就是误导。因此把“无契约只读放行”严格限定在 `analyze` 静态浏览，一键计划与写入一律 fail-closed。C-5 开头“没有契约不扫描”一句话文案需随 D-2 在 B3 CR 中同步修订为上述准确表述 `[CR]`。
- **裁决 2（非 strict `partial` 退出码）**：非 strict 默认 `partial=true` 返回 **`0`**（若 `--fail-on` 命中阈值则 `1`）。提示形式按 M-5 定稿：**人类可读告警 `PARTIAL result (coverage N%, budget wall Ms)` 固定输出到 stderr 首行，stdout 保持纯 YAML**；机读 `partial`、`coverage_pct`、`state` 放 C-1 可选 `workflow` 对象（随 C-1 MINOR CR；旧四动词默认省略，`xfast optimize` 新命令 profile 默认输出），**C-1 `summary` 是封闭对象（仅 3 个既有键），不往其中添加 PARTIAL 标记**。若用户希望在 stdout 首行也直接看到提示，唯一允许形式是合法 YAML 注释 `# PARTIAL result (…)` 且仅 `xfast optimize` 显式配置开启时输出（默认关闭）。新增 `--strict` 旗标（或 CI profile）使 `partial` 返回提议新码 **`6`** `[CR]`。
  - 理由：C-5 本身把 `budget_wall_s` 超时设计为“收敛输出 `partial=true`”而非致命错误，终端用户和 0.8 既有脚本看到 exit 0 知道命令正常跑完；对“没做完不能合入”的 CI 场景，`--strict` 提供硬阻断。缓解 exit 0 被误读为“全部完成”的手段是 **stderr 首行 `PARTIAL result (coverage …)` 强提示 + `workflow.partial` 机读显著标记（以及 `optimize` 可选 `# PARTIAL` 注释行）+ 文档退出码表写明 `0 ≠ 全部优化完成`**，同时绝不破坏 `xfast` 的 YAML 解析器（0.8 `analyze --help` 设计只接 YAML 的教训）。
- **裁决 3（新增退出码 6/7）**：支持架构提议 **`6` = strict 模式 `partial` 未完成**、**`7` = `rollback_failed`（含回滚冲突/备份损坏）**，均走 CR 写入退出码表后生效；`7` 永不归 0，不与 `0–5`、`64–66` 冲突 `[CR]`。

### A-P5 安全门禁放行尺度与外部适配器默认范围

- **裁决 1（P1 零容忍）**：书面确认 **1.0 GA P0 = 0 且 P1 = 0，且不接受任何 P1 书面风险豁免**（覆盖主程序、全部官方可选包与公开供应链）。若某非核心可选包带未闭合 P1，直接从 1.0 交付清单剔除并在范围表写明，不带伤放行。
  - 同步收紧并统一（M-12）：0.8.x 公开发布与 0.9 `--write` 功能开启也要求 **P0=0 且 P1=0**。口径完全统一为：**开发机内部自测不受发布门禁约束；任何离开开发团队受控环境的发布包（含内部预发布）或对外启用的 `--write` 均要求 P0=0 且 P1=0**（采纳架构“删繁就简”建议，删除原稿中内部预发布 P1 豁免的括号口子，消除与 D-11 字面的出入，属于更严而不放宽门禁）。理由：外部进程执行、包解压与自动多文件改写一旦发生 P1 级逃逸或数据损坏，影响面是普通 linter 的数倍；简单一致的规则也杜绝“内部包外流”的灰色地带。
- **裁决 2（外部适配器默认关闭与契约/CLI 统一规则，M-10）**：认可架构建议——C-5 `toolbox.allow_packs` 默认空、`allow_dependency_change` 默认 false；`xfast optimize` **默认只启用内置表驱动适配器**。外部 BYO 工具与官方可选包二进制遵循**“契约名单是上限、CLI 只收窄；未设非空名单时 CLI 显式旗标可一次性开启”**（D-12）：契约名单非空或命中 `forbidden_adapters` 时 CLI 只能选子集；契约未设非空名单且未命中禁用项时，`--pack <路径>` 本次启用可选包、`--adapter <id>` 本次启用 BYO，均记 `granted_by: cli_flag`（进 CLI CR `[CR]`）。用户显式给路径的**报告导入**允许默认处理（不执行第三方代码）。
  - 接受代价：用户第一次跑 `xfast optimize` 不会自动调用机器上已装的 ruff/eslint/clang-tidy，报告会明确列出“检测到本机可能存在但未启用的适配器”及开启方式提示（提示文本由固定模板生成，不执行探测写入）。用这一次显式开启换安全、确定性和扫描墙钟可预期，完全值得。

---

## 附录 B：原产品计划 5 个问题——架构答复引用核对

> 核对方法：以下引号内文字均**原样保留**逐字摘自 `design/Xfast-1.0-architecture.md`（合并前 sha256 前缀 `3396130bf608`）的原文摘录，并由脚本校验子串匹配。当时架构稿未给终稿的部分曾在本附录标 `待架构确认`；现已在架构复核回执 `design/Xfast-1.0-plan-review.md` §2.1–§2.5 得到技术终稿（汇总见 §0.5 A 与附录 E），下方“复核回执”注明最终去向，不改历史引文。

### 原 Q1：C-5/C-1 增量方式与 `run_id` / 输出逐字节确定性（对应假设 A-01/A-02）

- **架构答案摘要（已回答）**：
  - **C-5**：未冻结，走 draft 迭代窗口把 1.0 字段一次设计进冻结版（draft → candidate → B3 冻结），不必另起平行契约；新增可选 `toolbox`/`orchestrator` 对象（含 `allow_packs` 默认空、`allowed_adapters`、`forbidden_adapters`、`security_profile`），资源基线优先复用 `baseline.metrics` 的 `sys.*` 键而少改 `bench.metric` 枚举，补齐文档 `cpu_cores`/`memory_mb` 漏项（E 级）。
  - **C-1 / C-2**：C-1 先闭合 CR-012 双签并澄清 §4.5 键忽略规则，再在 0.9 走 MINOR CR 加默认省略的可选 `workflow` 对象与 `models[]`（不改 `run.mode` 枚举），默认省略保证旧 golden 字节不变；C-2 走 S 级 CR 加 `domain` 等可选字段，`automation` 三值不变。新建提议 C-8（工具协议，不改 C-4）、C-9（包清单/验签）、C-10（工作流运行报告 JSON）。退出码新增 6/7 提案走 CR。
  - **`run_id` 与确定性**：默认以内容哈希派生 `run_id`，计划本体与波动测量值分区处理。
- **原文引用**：
  > 架构 §5.2（C-1 行）：“新增可选 `workflow` 对象（默认省略”、“扩 `run.mode` 枚举是否加 `optimize` **优先不加**”。

  > 架构 §3.4：“`run_id` 由契约快照哈希 + 计划规范化哈希派生，**不用时间戳做主键**”。

  > 架构 §5.3（C-10 行）：“默认以输入与计划哈希派生 run_id”。

  > 架构 §3.7：“与 `scan`/`analyze` 的 C-1 YAML **必须逐字节相同**”；同时“`verify` 的实测耗时、CPU/RSS/IO 采样值与噪声区间本身随运行波动”。
- **结论与复核回执**：核心问题**已回答**；后续复核进一步定稿 `xfast optimize` 的 `run.mode` 固定映射（dry-run `"plan"`、写入 `"apply"`，M-3）与 `run_id`/`run_seq` 规范（T-A4，附录 E.4）。退出码 6/7 与 C-1 `workflow` 字段属流程未决（CR 未批），非架构未答。

### 原 Q2：dry-run 验证副作用隔离与非 git 回滚底座（对应假设 A-04/A-07，及 100% 回滚率前提）

- **架构答案摘要（已回答）**：
  - **验证副作用隔离**：dry-run 默认跳过落盘（可选 baseline bench 并支持 `--no-exec`）；外部改写只进 Shadow Tree（复制 `allowed_paths` 文本文件、排除 `.git`/`node_modules` 或只读引用、禁 symlink 逃逸、磁盘预算默认 ≤2× 源文件字节上限 512 MiB，空间不足拒绝硬写）；外部扫描缓存/`TMPDIR` 重定向到 run_tmp，扫前后做源文件哈希审计；QG13 强制严格 dry-run 目标目录 0 字节变化、journal 不留目标目录。
  - **非 git 与崩溃回滚**：`run_id` 目录下 `baseline_manifest`（含权限位、sha256 与预存未跟踪文件清单）+ 原文件字节副本（排除 `.git/**`）+ write-ahead 链式哈希 journal（fsync、截断半行忽略）；同目录临时文件原子 rename；回滚前比 `post_write_sha256`，发现外部并发修改不覆盖、记 `rollback_conflict` 与 exit 7；只删本次新建且未改动的文件；全量恢复后重算 `pre_tree_hash` 相等才成功；未完成 journal 阻断新写并提示显式恢复。
- **原文引用**：
  > 架构 §3.3：“不带 `--write` 运行时**只做 dry-run**”、“可选执行只读的 baseline `bench`”。

  > 架构 §4.5（QG13 行）：“dry-run 目标目录 0 字节变化”。

  > 架构 §2.6：“绝不让第三方工具直接在用户工作区跑 `--fix`”。

  > 架构 §3.4：“若两者都不等（存在并发外部修改）→ 不覆盖”。
- **结论与口径调整（D-13/D-14 + M-15）**：技术底座**已回答**，产品据此撤销“默认拒绝脏文件落盘”，改由字节备份保护脏工作区。外部并发修改的统计口径按 D-14 拆分（状态码服从 exit 7 安全告警，回滚恢复率与防覆盖保护率分列分母）。T-A4 回滚旗标/`run_seq` 终稿已在复核 §2.4 确认（采纳产品对已结束 run 免 `--revert-on-fail` 的裁决并补充全量预检、`--run-seq` 消歧，见 §2.2 第 5 步与附录 E.4）。**注：架构稿 §3.3 的“可选 baseline bench”已被本计划 D-01 收紧为“默认 dry-run 不启动外部 build/test/bench，仅 `--measure-baseline` 显式开启”，产品裁决优先（M-15）**。

### 原 Q3：多域模型组织、事实位图与 M-Arbiter 形态（对应假设 A-05/A-09）

- **架构答案摘要（部分回答）**：
  - **模型打包（已回答）**：采用多个独立 `.xfd` 文件（speed/resource/security/orchestrator 角色）+ 外置签名多模型清单，**不改 C-3 `.xfd` 格式**（512B 头、`format_version=1`、4 段布局、16B Node 与 fact u16 索引均不动）；仅 R09 `corpus_name` 或 16B `schema` 白名单不够用时才提 S 级 CR。事实层用 `facts-v1` 扩展表（`sys.*`/`sec.*`/`tool.*`）与 presence bit，不改 `facts-v0` 45 键含义，u16 上限 65,536 余量充足。
  - **M-Arbiter（原则已答、终稿未拍）**：L3/策略模型负责优先级/排序/模板 ID 建议，硬策略过滤由确定性代码终裁；跨域冲突默认取更保守动作；若编排模型训练数据不足，0.9 RC 评审可由模型负责人举证切换为确定性规则策略表。
- **原文引用**：
  > 架构 §5.2（C-3 行）：“首选方案：不改 C-3 格式”、“每个模型独立一个 `.xfd` 文件”。

  > 架构 ADR-020：“多模型并存采用“多 `.xfd` 文件 + 签名清单”，不改 C-3 格式”。

  > 架构 §6.3（模型行）：“1.0 允许用确定性规则策略表承担编排决策”。

  > 架构 §1.3（规则行）：“跨域冲突默认取更保守动作而非更高 impact”。
- **复核回执（T-A1 已由复核 §2.1 终稿回答，原待确认关闭）**：A≤40/B≤80 是**语料可编译配额**而非 `verified-auto` 白名单（首批白名单资源 ≤15、安全 ≤10，可不足额）；给出 T1 200k 节点池切分（90k/40k/30k/10k/20k/5k + 预留 5k）与内置 5 个静态 `.xfd` 双帽（≤52k 节点、未压缩 ≤6.5 MiB、UPX 后模型+规则 ≤4.5 MiB）；跨域全序采用前置 Guard + 元组 `(tier_class, impact_rank, precedence, rule_id, action_ordinal)` 依次按升/升/降/升/升比较，不修改 C-2 `precedence` 去塞跨域优先级（完整参数与砍项梯队见附录 E.1）。

### 原 Q4：外部 CLI 适配器跨平台隔离底线与安全预审准入（对应假设 A-03）

- **架构答案摘要（大部分已答）**：
  - **命令与注入**：`argv` 数组直传不经 shell，占位符只限枚举变量与响应文件；外部工具 `--fix` 仅 Shadow Tree。
  - **进程与资源**：POSIX 独立进程组 + 200ms+200ms SIGTERM/SIGKILL + `waitpid`；Windows Job Object `KILL_ON_JOB_CLOSE`；EOF 后超时杀整组；超时主机计时（`budget_ms` ≤60s）、单进程 RSS 默认 512 MiB、聚合 RSS 与全局子进程信号量（`min(cores,4)`）上限；退出零残留入硬门。
  - **环境变量**：严格白名单 env、隔离 HOME、剥离全部敏感 token/密钥变量；C-5 用户 `commands` 信任域单独处理。
  - **网络分层**：`kernel_enforced`（如 Linux `unshare -n`）与 `policy_only` 分开报告，不伪报沙箱。
  - **平台底线与安全预审**：隔离不达标外部工具限 `read-scan` 或仅 `report_import`，未原生验证平台禁一键写；安全审计两轮预审并列出完整证据包清单（§4.4.5）。
- **原文引用**：
  > 架构 §2.3（调用行）：“只允许 `argv` 直传，不经 `/bin/sh -c` 或 `cmd /c`”。

  > 架构 §4.4.1：“禁止把 `policy_only` 宣传为“沙箱保证零联网””。

  > 架构 §6.3（E-09-4）：“阻断外部适配器在 `--write` 下启用（只允许纯离线 `report_import`）”。

  > 架构 §7.1（R-3）：“对应外部适配器在 macOS/Windows 默认只能 `read-scan`（除非该平台通过 QG14 对应项）”。

  > 架构 §7.1（R-5）：“把安全审计拆成两轮：0.9 RC 前做“工作流写入 + C-8/C-9 协议与包格式”专项预审”。
- **复核回执（T-A5 技术终稿已确认，原第 1/3 问关闭；第 2 项仍属环境 BLOCKED）**：
  1. `policy_only` 与外部证据逐类矩阵已定（完整矩阵已收录于 §2.4）：外部工具自报指标与安全结论一律标 `imported` 不作 `measured`；`policy_only` 下外部安全结果不作 `keep` 的安全验证证据（安全 keep 仅内置离线断言 + G 门）；主进程独占窗自测物理指标可作 `measured` 但须并列标注 `network_enforcement: "policy_only"`。
  2. C-9 终选写死：**纯 Ed25519**（RFC 8032 原始 manifest 字节分离签名，`manifest.sig` 128 hex+LF，不用 minisign）+ **Stored ZIP（method=0）**（禁 Zip64/加密/数据描述符/链接，目录态同规则）；Ed25519 Rust 验签 crate 未离线 vendor 过三关为 **BLOCKED B-1**（严禁手写曲线运算）。
  3. macOS 原生进程树强杀与资源采样验证结论仍 **BLOCKED**（属 B-3 原生 runner 未决，须原生环境补证据，非方案未定）。

### 原 Q5：无契约行为与 C-5 首句原则统一（对应假设 A-10）

- **架构答案摘要（给出建议，已由 PM 本次裁决收口）**：
  - 架构 P-4 建议只读 `analyze`/`scan` 无契约放行、写入 fail-closed exit 66；§3.5 失败矩阵写“1.0 一键命令 fail-closed（走 E-C5-09 exit 66）”；§5.2 C-5 行建议“无契约可 scan，但写操作/外部适配器必须显式契约或显式 CLI 授权”。三处表述存在“一键 dry-run 算只读还是一键 fail-closed”的缝隙。
- **原文引用**：
  > 架构 §8（P-4）：“纯只读 `analyze`/`scan` 在无契约时允许继续跑”。

  > 架构 §3.5（失败语义矩阵）：“1.0 一键命令 fail-closed”。
- **产品终裁（见 D-09 / A-P4）**：`analyze` 无契约只读静态放行（降级、无 patch、无外部执行）；`xfast optimize` 含 dry-run 计划与一切写入无契约 exit 66 fail-closed。
- **复核回执（T-A2 / T-A3 已由复核 §2.2/§2.3 终稿回答，技术问题关闭）**：C-5 `language` 补 `swift`、C-2 `stack` 只加 `generic`、`domain` 可选默认 `speed`、C-1 `run.stacks` 不扩枚举（映射表见附录 E.2）；无契约 `analyze` 固定用 `no_runtime_metrics_imported` + `patch:null`、`findings[].advisory: true` 等既有封闭/已有字段组合，不改 C-1 字节（精确值见 §A-P4 与附录 E.3）。剩余仅为 C-5 B3 首句文案修订与 C-2/C-5 S 级 CR 实施（B-5/B-6）。

---

## 附录 C：技术架构纳入摘要（9 域边界、协议契约与 ADR 提案）

> 本附录把架构稿的技术设计按产品合并口径收敛收纳，供架构/Rust 核心/模型实施对接；细节论证以架构稿及后续获批 ADR/CR 为准，本附录不冻结内部 Rust 结构。

<details>
<summary><b>C.1 九个模块域职责与边界（采纳架构 §1.3，产品红线同步生效）</b></summary>

继承 0.8 单向依赖三硬规则（模型无 IO、Adapter 不依赖 Core 且互不调用、Output 不依赖 Model），并加两条 1.0 硬规则：**工作流层不得绕过 `patch`/`verify` 自行写盘或自行判 keep**；**安全策略与权限由统一 Guard 执行，适配器与模型不得自行解释 `--write`**。

| 模块域 | 1.0 核心职责与新增内容 | 复用 0.8 / 契约 | 边界红线（禁止事项） |
|---|---|---|---|
| 1. CLI（`xfast-cli`） | 参数与退出码映射；新增 `xfast optimize`、`xfast rollback`、`xfast pack`（本地只读 list/verify 与本地路径 install，安装≠启用）入口与 `--pack`/`--adapter`/`--goal`/`--tier`/`--strict`/`--measure-baseline`/`--run-seq`/`--state-dir` 等旗标透传 `[CR]` | 退出码 0–5/64–66（6/7 走 CR）与双旗标；极简解析（lexopt 待核或 std）；stdout 纯净 | 不在 CLI 写业务判定；不混人类进度到 stdout（进度、`PARTIAL`、`ROLLBACK FAILED` 告警走 stderr 且非 TTY 关色）；不新增隐式写盘旗标 |
| 2. 核心（`xfast-core`） | 契约 → inventory → 路由 → 事实归并 → 推理 → 冲突裁决 → 统一策略硬过滤 → 候选动作；规模/档位定档与预算守卫 | C-5 解析、LPT 分片 + `std::thread::scope`/`mpsc`（不引 rayon）、150/170/180 MB RSS 阶梯 | `forbidden_paths` 优先于模型 impact；模型输出不直接写盘；跨域规则 ID 命名空间隔离防重名 |
| 3. 事实层（`xfast-facts`） | `facts-v1` 注册表：新增 `sys.*`（CPU/RSS/IO/启动/后台）、`sec.*`、`tool.*` 命名空间；Fact 带来源标签与 presence bit 区分“未采集”与“0” | `Vec<u64>` 位图 + `Vec<f32>` + static 表（不引 bitvec）；fact 向量供 G1/A2 等价复用 | 不改 `facts-v0` 45 键语义；未测值绝不填 0 冒充测量 |
| 4. 模型（`xfast-model`） | 多 `.xfd` 只读加载（路由/速度/资源/安全/策略）与模型清单 sha256 核对；输出 `Trace`/`decision_path` | C-3 `.xfd` 512B 头、R01–R18（拒载 exit 4）、16B 扁平节点非递归遍历、单节点 <1 µs、不 mmap | 不改 C-3 格式（首选多文件 + 清单）；不在进程内训练/热更新；叶节点只出封闭 rule/action/template ID，**绝不生成 shell 命令字符串** |
| 5. 规则（`xfast-corpus` + `rule-src`） | 规则域 `domain: speed/resource/security`（默认 `speed`）、互斥组 `resource_budget_guard`/`security_guard`（`prefer_conservative`）、离线漏洞版本区间静态表；构建期抽取编译 | C-2 Rule IR（`domain`/`stack=generic`/冲突枚举走 S 级 CR，`automation` 三值不变；跨域排序全序在策略表常量而非改 `precedence`）；训练/编译不进发行包 | 运行期不摄取外部文章生成规则；不把“关测试/放宽校验”当安全优化建议；A/B 级语料配额不等于自动应用白名单（T-A1） |
| 6. 工具适配（`adapters`） | 内置表驱动解释器、C-8 外部协议客户端、C-9 清单与包校验、SARIF 子集/导入解析、Shadow Tree 回收 diff、BYO 管理 | ADR-004 外部进程隔离思想、A1 表驱动（单表 ≤200 行）、C-4 分帧/超时理念（不改 C-4 本身） | 不加载 `cdylib`、不内嵌 WASM、不静态链接第三方大工具；不在真实工作区执行外部 `--fix`；不拼 shell 字符串 |
| 7. 工作流（`workflow` / Interlock） | 五段状态机 + `aborting`/`rolling_back`、冲突 DAG 与批次/bisect、journal 与字节备份回滚、崩溃恢复、独占测量窗调度 | ADR-012 双钥匙、C-5 `budget_wall_s` 与 `partial` 规范 | 不跳过 G1–G6；不用 `git reset`/`clean`；不删非本次新建文件；不同时跑两批 bench；被 revert 项本轮黑名单 |
| 8. 报告（`xfast-output`） | C-1 固定键序英文报告 + C-1 可选 `workflow` 摘要 + C-10 `workflow-run-report` 渲染（含四组清单视图与 sha256 引用） | 手写 YAML/JSON emitter（B1 触及 v1.0 §4.5 字面须单独 CR）、秘密脱敏；`patch.unified_diff` 含 LF `\n` 且以换行结尾 | 不改 C-1 既有键序、`additionalProperties:false` 与 `summary` 封闭 3 键；未批 CR 前不输出新键；规则 ID 与 `evidence.fact` 用 **3–5 段且第 2 段起首字母为字母**（`sys.cpu_ms` 2 段键只能进 `metrics`/`budgets`，不能进 `evidence.fact`）；`impact_source` 用三段连字符 slug；`rule_id` ≤160 字符；C-1 文案全英文 ASCII ≤200（禁 `≈`/`≥`/`→`/中文）；`evidence.fact` description 随 C-1 MINOR CR 从 `facts-v0` 更新为 facts 注册表；不输出绝对路径/主机名；纯执行步骤不伪造 `decision_path` |
| 9. 安全（横切 `guard` + 安全规则域） | 契约安全闸与 VR1–VR7、路径/symlink/ADS/Windows 保留名遏制与 TOCTOU 复核、子进程 env 最小化与进程树回收、网络分层标签、包验签/解压炸弹/Zip-Slip 防护、秘密脱敏器 | C-5 1 MiB/64 层/重复键拒绝、显式契约路径不回退、r4 已关闭 P1/P2 修复经验 | Guard 配置不接受适配器或模型覆写；不宣称 `policy_only` 是内核级零联网；不执行工具返回的“建议 shell 命令” |

</details>

<details>
<summary><b>C.2 外部协议 C-8、清单与包 C-9、运行报告 C-10 及 C-1–C-7 演进边界（均为提案 / 待 CR）</b></summary>

**提议新契约（编号待 `contract-freeze-record.md` 登记，登记前称“提议 C-8/C-9/C-10”；1.0 GA 前须全部 frozen）**：

| 提议契约 | 名称与管什么 | 明确不管什么 | 关键约束摘要 | 目标冻结点 |
|---|---|---|---|---|
| **C-8** | `tool-adapter-protocol`：主机与外部适配器 stdio NDJSON 协议 | 不管工具内部实现；不定义 `cdylib` ABI；不承载 pyagent cProfile（留 C-4） | UTF-8 无 BOM 单行紧凑 JSON + LF（禁 CRLF），单帧 ≤1 MiB；首帧 `hello`（3 s 超时重试 ≤1）核对 `proto`/`adapter_id`/`tool_version` 防串线；封闭 `probe`/`scan`/`plan`（**无 `apply`**），严格一问一答主从单向（无反向 RPC）；EOF 后 200ms 退出、再 200ms SIGKILL 整组；返回相对 POSIX 路径（拒 `..`/绝对/盘符/控制字符）；diff ≤256 KiB、findings 默认 ≤1,000 条/页（游标分页），大产物走 `artifact_ref`（相对文件 + sha256，≤64 MiB）；错误码封闭枚举 | 0.9 早期 draft → **0.9 RC 前 frozen** |
| **C-9** | `adapter-pack-manifest`：适配器/可选包清单与验签格式 | 不定义在线商店/在线索引协议；不做跨版本自动迁移 | 手写校验 JSON（`manifest.json` ≤1 MiB、深度 ≤64、拒重复键、`additionalProperties:false` 语义）；`adapter_id` 小写连字符、上游 40 hex commit + SPDX 许可；`argv_template` 数组直传；权限声明（`network` 默认 `deny`、`fs_write` 默认 `none` 或限 `run_tmp`/`declared_build_dirs`）只能收紧不能放宽 C-5；单包一工具。**签名与容器终选（M-14）**：签名固定 `ed25519`（RFC 8032 纯 Ed25519 对原始 `manifest.json` 字节签名，不二次序列化；`manifest.sig` 存 128 位小写 hex + 末尾单个 LF 共 129 字节；`key_id` 必填于 manifest 内随正文受签；内嵌 32B 根公钥表，拒绝包自带公钥自证；吊销按 `(pack_id, version, manifest_sha256)` 与 `key_id` 粒度随签名主版本或签名吊销文件发布）。归档固定 **ZIP（统一 `.zip` 扩展 + C-9 固定 profile）且仅允许 Stored（method=0）条目**：禁 Zip64/加密/数据描述符/符号与硬链接；`manifest.files` 逐项登记精确字节数与 sha256，**除 `manifest.sig` 外任何未在 `manifest.files` 登记或缺失的文件一律拒装**；`--pack <dir>` 目录态按完全相同规则校验（先验签原始 manifest 再核文件集与哈希） | 0.9 中期 draft → **0.9 RC 前 frozen** |
| **C-10** | `workflow-run-report`：一键运行完整可复核审计记录（JSON） | 不替代 C-1 用户主报告（C-1 可选 `workflow` 只放摘要与 C-10 相对路径/sha256 引用）；不写秘密明文 | `run_id` 严格为 `sha256:<64hex>` 内容寻址身份（preimage 规则见附录 E.4，不含 `run_seq`/时间戳/pid）；区分 `run_id` 与 `report_file_sha256`（完整文件字节哈希）；`run_seq` 整数 ≥1 放明确的非内容寻址元数据区；撤销记录关联原 `rolled_back_run_id`；记录契约 sha256、模型 sha256 集合、适配器清单 sha256、`pre_tree_hash` 与最终树哈希、全部 `items[]`（状态、`reason_codes`/`overruled_by`、trace 摘要、G 门逐项 pass/fail 与 `verdict_basis`）、批次/bisect 树、`measured` vs `estimated` verify 结果与样本、journal 哈希链、`partial` 原因；封闭对象 + `schema_version` 常量，手写固定键序 emitter | 0.9 `--write` 开放前 candidate/draft 受控 → **1.0 GA 前 frozen** |

**既有契约 C-1–C-7 演进（0 字节静默修改；全部走 CR）**：

| 契约 | 当前冻结/草案事实 | 1.0 演进路径与兼容纪律 |
|---|---|---|
| **C-1** YAML v1 | frozen 1.0.1（CR-012 待核心联署+用户追签）；`additionalProperties:false`；`metrics` 键须含点号且为 number；`budgets[]` 指标键为 `metric`（≥2 段点号格式）、`declared_by` 禁下划线 | ① 0.8.x：闭 CR-012、澄清 §4.5 忽略未知键 vs `additionalProperties:false`；② 0.9 MINOR CR：加默认省略的可选 `workflow`（含 `partial`/`coverage_pct`/`state`/`run_seq`/`contract_status` 等拟定键，`optimize` profile 默认输出）、`models[]`（`role` 列全 router/各域/策略角色，`run.model` 填主模型，`run.id` 填 `run_id`），不扩 `run.mode`、**不扩 `run.stacks` 枚举**、不加必填顶层键（旧 golden 字节不变），同步把 `evidence.fact` description 更新为 facts 注册表；③ 资源指标进 `metrics`（`sys.*` 点号键），未测进 `budgets`（`observed:null, status:unknown`）；**不扩 `degraded_reason` 封闭值**：无契约 `analyze` 按 T-A3 用 `no_runtime_metrics_imported` 组合输出（M-6/M-13） |
| **C-2** Rule IR | frozen 1.0.1；`source.skill` 7 值、`stack` 11 值、`conflicts.group` 5 组、`conflicts.policy` 原 5 值、`automation` 3 值均封闭 | **S 级 CR（M-11/T-A2 精确范围）**：加可选 `domain`（`speed` 默认省略，`resource`/`security` 显式）、`stack` 增 1 值 **`generic`**（不加 `cross`）、`conflicts.group` 增 `resource_budget_guard`/`security_guard`（5→7，不另造互斥组名）、`conflicts.policy` 增 `prefer_conservative` 并加对应 `allOf` 绑定（`if group const resource_budget_guard/security_guard then policy const "prefer_conservative"`，保持每组锁唯一 policy）；可选 `source.kind`（0.8 规则默认 `rule` 省略，只增枚举）与真实可审计语料来源说明。`precedence` 语义与既有 5 组不动（跨域全序在策略表常量，不改靠加大 `precedence`）；`automation` 与 `channel` 三值/四值不改；规则重跑 recall/precision 门不降；需模型+核心+架构联署 |
| **C-3** `.xfd` 头 | frozen 1.1.0（512B 头、`format_version=1`、`section_count=4`、R01–R18、fact u16） | 首选不改格式：多 `.xfd` 文件 + 签名清单列 `model_role`→路径/sha256/`model_id`；仅 R09 `corpus_name` 或 16B `schema` 白名单不足时提 S 级 CR 扩白名单，不碰布局与 Node |
| **C-4** Agent NDJSON | frozen 1.0.0（`cmd`/`collect` 封闭） | **0 字节改动**，继续专用于 pyagent profile；通用工具走 C-8 独立 `proto`，测试用 `proto` 防串线 |
| **C-5** project-contract | draft 1.0.0-draft / md draft.2（未冻结，B3） | 借未冻结窗口在 0.8.x–0.9 一次设计进 B3 冻结：闭 VR1–VR7（D-1）与 D-2（按 D-09 改文案与首句）、补 `cpu_cores`/`memory_mb` 文档表（E 级）、`language` 枚举补 **`swift`**、加可选 `toolbox` 对象（`allow_packs` 默认空、`allowed_adapters`/`forbidden_adapters`、`primary_goal`），词表映射 CR 按附录 E.2（T-A2）；`forbidden_paths` 非空与 `scope.allow_*` 默认 false 不变；查找优先级不回退 |
| **C-6** 树 IR | 文件未建、未冻结（CR-010 Q-07） | 仅构建/训练/CI 交接使用，运行期只加载 `.xfd`；加可选 `domain` 与 `fact_namespace` 校验；若用于交接须在 0.9 前定稿冻结，否则范围表写明不走 rattle 交接 |
| **C-7** generation-record | draft（rattle 字段强绑定，C1–C4 与 T-36 未闭合） | 采纳架构方案 A（ADR-021）：C-7 保持 **rattle lineage 专用**（闭自身 C1–C4，I5 只认 frozen，I6 `claimed=false` 不改）；Python CART / 规则表构建溯源走 **SBOM + 脚本 sha256 + 输入规则/语料哈希 + 随机种子 + 输出 `.xfd` sha256** 签名清单，不伪造 bazel/lean/rattle 字段、不把 C-7 拉伸成工具包溯源 |

</details>

<details>
<summary><b>C.3 代码预算、拟新增 ADR 与被否方案索引（继承 ADR-015）</b></summary>

**代码与预算原则**：0.8 模块约 10,200 行 ADR-015 目标不被通用框架抵消；1.0 新增主二进制 Rust 目标上限合计 **≤7,000 行（±20%，超出须 CR 说明）**——工作流状态机/DAG/journal ≤1,800，C-8 客户端与受限解析 ≤1,600，C-9 清单/验签/安装 ≤1,400，`sys.*`/`sec.*` OS 采样（直接调 `/proc`/`wait4`/`kernel32`/`psapi`/`proc_pid_rusage` 等系统接口，不引第三方 crate）≤1,200，多模型封装 ≤400，报告/校验增量 ≤600。超支优先砍内置外部工具适配表项，不砍契约/安全校验。验签 crate 若引依赖必须过许可、`cargo bloat` 后 ≤8,388,608 B、`unshare -n` 离线三关；验签/SHA-256/路径守卫/R01–R18/回滚/脱敏永不裁剪。**验签落地硬规则（M-14）**：验签 crate 固定精确版本且**严禁手写椭圆曲线/群运算代码**（当前离线三关未过、crate 未缓存，状态 BLOCKED B-1）；安装时先对包内读出的**原始 `manifest.json` 字节**验 `manifest.sig`（绝不 parse 后重序列化再验），再逐文件复算 sha256 与声明字节数并核对文件集合相等，**全部通过后才原子 rename 到 `0700` 内容寻址缓存**（`<pack_cache>/<sha256>/`）；Stored ZIP 中央目录校验手写解析（无 deflate/inflate 依赖，预算含在 C-9 ≤1,400 行内）。

**拟新增 ADR（ADR-016…024，全部 Proposed，批准 ADR 不等于已改契约）**：

| 拟编号 | 主题与核心结论 | 关联 |
|---|---|---|
| ADR-016 | 独立 C-8 外部协议 + Shadow Tree，不改 C-4（无远程 apply） | C-8 CR、QG14 |
| ADR-017 | 四轨聚合与离线签名可选包治理（拒 `cdylib`/WASM/在线商店） | C-9 CR、QG14 |
| ADR-018 | Interlock 为硬策略状态机，模型仅在白名单节点决策 | C-10、C-1 `workflow` CR、QG13 |
| ADR-019 | 无 Git 依赖事务回滚 + 确定性 bisect（禁 `git reset/clean`） | QG13、exit 7 |
| ADR-020 | 多 `.xfd` 文件 + 签名清单，不改 C-3；C-1 只加默认省略可选字段 | C-1 MINOR CR、C-6 |
| ADR-021 | C-7 保持 rattle lineage 专用，非 rattle 溯源走 SBOM 清单 | C-7 自身冻结、C-1–C-4 不动 |
| ADR-022 | 证据分级（`measured`/`imported`/`estimated`）与噪声带非回归判定（按 D-08 统一阈值） | QG12 会签 |
| ADR-023 | 安全默认只读、P1 GA 零容忍（D-11）与秘密/env/路径红线 | QG14、ADR-023 会签 |
| ADR-024 | 版本不跳版与“能力缺口 → 范围/版本标签降级”映射 | 0.8.x→0.9→1.0 全阶段 |

**已否决方案（产品背书维持否决）**：第三方工具/运行时/tree-sitter 全静态进主包（击穿 8 MiB）；`cdylib` 与 WASM 插件；扩 C-4 塞通用 `scan/fix` 命令；改 C-3 头多模型段；C-1 加默认必填键或静默扩 `run.mode`；拉伸/伪造 C-7 字段；LLM 或在线 API 编排与生成补丁；模型决定跳过 G 门或回滚；用 `git reset --hard`/`clean` 回滚；默认 `--write` 或 `--yes`/`--force` 绕过 `--revert-on-fail`；运行期联网下载包/工具/漏洞库；全程乱序并发 apply/verify 致测量互抢；为赶 1.0 跳 0.8.x/0.9 或放宽 8 MiB/250 ms/60 s/recall 门。

</details>

---

## 附录 D：自检与验证记录

| 检查项 | 结果 |
|---|---|
| 是否合并为单文件且非简单拼接 | 是。本文一份覆盖定位/聚合/工作流/路线/指标/风险，冲突处均以 §0.3 D-01…D-16 与附录 A 裁决并写明取舍理由；两份输入原稿保留未改 |
| 是否纳入指定架构内容 | 覆盖：9 域（附录 C.1）、四轨聚合（§1.4、D-05）、C-8/C-9/C-10（附录 C.2）、Interlock 状态机与模型边界（§2.2/§2.3）、journal/回滚与 bisect（§2.2/§2.4、附录 C.3）、QG12–QG14（§3.1）、0.8.x→0.9→1.0 路线（§0.2、§3.2–§3.4） |
| P-1…P-5 是否逐条给产品决定与理由 | 是（附录 A-P1…A-P5），含默认 dry-run、代号 `Interlock`、官方包数量与计数、资源阈值承诺口径、无契约只读放行/写入 fail-closed、非 strict `partial` exit 0（`--strict` 为 6，CR 后生效）、GA P0=0 且 P1=0、外部适配器默认关闭 |
| 原 5 个问题是否逐条引用架构原文且未答不编 | 是（附录 B 原文摘录逐字未改、脚本核验通过）；当时未答的 T-A1…T-A5 现已并入架构复核终稿（§0.5 A 标已确认 + 附录 E 参数全集），不再标“待架构确认” |
| M-1…M-15 是否逐条落实 | 是（落实清单见下方 M 表），行号按复核基准版 615 行（sha256 `1c84705f…`）标注；产品 D-01…D-16 方向全部保留，无与产品裁决冲突的修正项（故无“需架构再看”项）；M-12 额外主动删除全部内部预发布 P1 豁免括号以彻底对齐 D-11 |
| CLI 动词与回滚命令 | 选定 `xfast optimize`（理由见 D-04/A-P1）与 `xfast rollback` |
| 开头五要素与篇幅控制 | §0 依次给出执行摘要、版本路线表、关键决策表、Top 风险、未决项；正文 §1–§5 收敛为产品核心决策与验收，重技术细节折叠/收纳于附录 C |
| 0.8 冻结设计与契约未改动 | 已实测：合并前后对 0.8 签字设计、CR-010 提案、C-1/C-2/C-3/C-4/C-5 相关 spec、freeze-record、cr-log 及两份原稿共 14 个文件重算 sha256 比对，14/14 `OK` 零字节变化；23 段架构引用逐字匹配脚本 PASS |
| 未写代码 | 全文无实现代码块、无伪代码，仅表格、文字与行内标识符/旗标引用 |

**M-1…M-15 逐条落实清单**（原行号对应复核输入版 sha256 `1c84705f…`）：

| 编号 | 原位置 | 落实状态与落点 |
|---|---|---|
| M-1 | §0.5 A（L75–L81） | 已落实：标题与状态改为“架构已确认（仅剩 CR/会签实施）”，附 5 行终稿摘要；原问题留档于附录 B |
| M-2 | D-01（L41）、§2.2 第 2 步（L199）、§2.4 dry-run（L234） | 已落实：`[CR 核对]` 改“架构复核可行”，三处统一 `--measure-baseline`（走 CLI CR）与 run_tmp 在目标根外 `0700`/`--state-dir` 非目标路径；另同步 §A-P1 |
| M-3 | §2.1（L194）与 D-04（L44） | 已落实：dry-run 固定 `run.mode: "plan"`、写入固定 `"apply"`，不扩枚举；同步附录 A-P1 与附录 B Q1 回执 |
| M-4 | D-05（L45）、A-P2（L398）、§1.4 轨 3/4（L160–L161） | 已落实：基线 3 包服从 P1 剔除按实披露；≤3/≤8 仅计正式矩阵、超配额仅 `experimental` 或不列；轨 4 同步 `manifest.json`/`manifest.sig` 与 D-12 授权规则 |
| M-5 | D-10（L50）、§2.2 第 5 步（L205）、A-P4 裁决 2（L429） | 已落实：`PARTIAL result…` 与 `ROLLBACK FAILED…` 默认 stderr 首行 + 可选 `workflow` 机读，stdout 纯 YAML、`summary` 3 键不动，`# PARTIAL` 仅 `optimize` 显式配置可选；并清扫 §2.2 置顶告警行、SC-5、WF-3 残留“首行”表述 |
| M-6 | D-09（L49）/A-P4 裁决 1（L426） | 已落实：D-09 指引 + A-P4 完整列出 T-A3 精确 C-1 字段、`W-C5-NO-CONTRACT` ASCII 单行 stderr 与 `contract_status` 位置，不改 C-1 字节 |
| M-7 | §2.2 第 5 步（L205）、§2.1（L193）、C.1 CLI（L541） | 已落实：rollback 不依赖契约（绝不 66 拒滚）、全量预检（任一冲突 0 写入 exit 7）、目标 `baseline_manifest`、`--run-seq` 消歧、`rolled_back_run_id`、stdout/预览纯净；同步 §2.4 存储路径 `runs/<64hex>/attempt-<run_seq>/` 与 C.1 CLI 旗标 |
| M-8 | Top 8 底线（L69）、§2.4 网络分层（L237） | 已落实：`network_enforcement: policy_only` 替换；补 C-5 `constraints.network` 仅 `deny`/`allow`（写 `policy_only` exit 64）与 `policy_only` 无法 100% 捕获外发说明 |
| M-9 | §2.4 末尾 / QG14 关联 / RS-4（L327） | 已落实：§2.4 收录完整 4 行逐类裁定矩阵；RS-4 补外部自报不得标 `measured`、安全结论用 `verification_status`；§1.3 标签说明同步 |
| M-10 | D-12（L52）、A-P5（L437） | 已落实：统一“契约名单是上限、CLI 只收窄；未设非空名单时显式旗标一次性开启（`granted_by: cli_flag`）”，`--pack` 管包、`--adapter` 管 BYO；注明不影响 `scope.allow_*` 硬边界；同步 §1.4 轨 3/4 |
| M-11 | 0.9.0（L271）、C.1 规则/报告（L545/L548）、C.2 C-2 行 / §0.5 B | 已落实：C-2 `domain`（默认省略）、`stack` 仅加 `generic`（非 cross）、2 新冲突组 + `prefer_conservative` allOf 组锁绑定、`precedence` 不动；报告行补 3–5 段 ruleId/`evidence.fact`、`sys.cpu_ms` 2 段只进 metrics/budgets、`impact_source` slug、英文 ASCII ≤200、unified_diff LF 结尾与 description CR |
| M-12 | E-09-6（L281）括号 | 已落实且全局加严对齐：删 E-09-6、A-P5、SE-1 全部内部预发布 P1 豁免括号，统一“仅开发机内部自测不受发布门禁约束，任何离开发团队包/对外 `--write` 均 P0=0 且 P1=0”（比现状更严，架构已表态支持） |
| M-13 | SP-2（L315）、C.2 C-1 行（L568） | 已落实：SP-2 写明 `stats.nodes` 单次 run 全局累计跨分片统一扣减（超顶 `pruned`+`partial`、workers 字节一致、入 B2）与 90k/40k/30k/10k/20k/5k+5k 分配；C-1 行写“不扩 `degraded_reason`”+ T-A3 默认用法、`models[]`/`run.model` 分工、`budgets` 正则 |
| M-14 | C.2 C-9 行（L561）、C.3 代码预算段（L581） | 已落实：纯 Ed25519 原始字节签名、`manifest.sig` 128 hex+LF、`key_id` 入 manifest 受签、内嵌 32B 公钥、禁自证；Stored ZIP method=0、禁 Zip64/加密/描述符/链接、严格文件集相等、目录态同规则；C.3 补禁手写曲线运算、先原始字节验签再核 sha256 后原子 rename 到 `0700` 缓存 |
| M-15 | 附录 B Q2 原文引用及结论（L466–L475） | 已落实：原文引用一字未改（脚本复验 23/23 逐字匹配），结论段末补“`--measure-baseline` 收紧覆盖 §3.3 可选 baseline bench，产品裁决优先”注记；同时把 Q1–Q5 回执同步为复核已答终稿状态 |

---

## 附录 E：T-A1…T-A5 架构技术终稿参数表（并入自复核 §2.1–§2.5）

> 来源：`design/Xfast-1.0-plan-review.md` §2.1–§2.5。以下为产品合并计划认可的终稿参数，供 CR 起草、模型编译与测试 fixture 直接引用；仍需按对应契约 CR 与实测验证落地。

### E.1 T-A1：配额、节点/字节双帽与跨域优先级全序

**(1) 规则与自动化配额（双层分离）**

| 配额项 | 上限 / 规则 | 与自动化标签的关系 |
|---|---|---|
| 新增 A 级语料规则 | 每域 **≤40** 条（资源 + 安全合计 ≤80 A） | 指**结构化可编译规则**（有成对代码/frontmatter，编译为事实谓词 + 模板候选），**不等于 `verified-auto`**（对照 0.8 约 100 A 仅约 40 进自动白名单） |
| 新增 B 级语料规则 | 每域 **≤80** 条（合计 ≤160 B） | 对应 `automation: "advisory"`，全部只读建议，`patch: null`（推荐最干净） |
| 新增 `import_only` 内置映射规则 | 每域 **≤40** 条 | 外部 SARIF 未映射 rule 记 `imported_unmapped` 如实计数，**不占配额但不得静默丢弃、不判 `safe`** |
| 首批 `verified-auto` 白名单 | **资源 ≤15 条、安全 ≤10 条**（在 A 配额内再收敛） | 硬上限非目标，**允许不足额甚至安全 0 条**（只读交付）；每条须过全部 G 门与黄金正反 fixture，安全每条须 **PM + 安全双签**，recall/precision 不降 |
| 树深与路径 | 单规则 `decision_path` ≤32 项、树深 ≤12；L3/排序单棵小树 depth ≤6 | 骨架树复用与子树合并编译，不为每条规则独立深树撑爆节点 |

**(2) T1 `stats.nodes ≤ 200,000` 运行期展开池（单次 run 全局累计扣减，跨分片确定性归并；被路由关闭的域不占额度；外部导入映射 findings 不耗内置树展开预算）**

| 预算池 | T1 节点展开配额 | 占比 |
|---|---:|---:|
| 速度域 L2 判别树展开 | **90,000** | 45% |
| 资源域判定树展开 | **40,000** | 20% |
| 安全域判定树展开 | **30,000** | 15% |
| L1 Router 共享路由树（跨域共享一份） | **10,000** | 5% |
| L3 / 策略模板排序树（每 Hit depth ≤6 小树） | **20,000** | 10% |
| Interlock 编排模型树（若用树；若 0.9 RC 选确定性策略表则并入预留池不挪用） | **5,000** | 2.5% |
| 预留余量（硬顶不预分配，全局累计达 200,000 停止展开、按稳定顺序记 `pruned` 并 `partial`） | **5,000** | 2.5% |
| **合计** | **200,000** | 100% |

**(3) 内置静态 `.xfd` 双帽（编译进 slim 主包部分）**：每文件固定开销 512B 头 + 4×32B 段表 = 640B，节点数组 `16×N` B；因 `leaf_payload` 编码仍待模型确认（B-7），必须同时卡节点与字节。

| 内置文件 | 静态节点上限（`header.nodes`） | 单文件未压缩字节上限 | 说明 |
|---|---:|---:|---|
| `router.xfd`（L1 跨栈路由） | ≤3,000 | ≤512 KiB（524,288 B） | — |
| `speed.xfd`（速度 L2+L3 森林） | ≤22,000 | ≤2.5 MiB（2,621,440 B） | 承接 0.8 ~18k 目标留 ~4k 余量 |
| `resource.xfd` | ≤12,000 | ≤1.5 MiB（1,572,864 B） | 共享骨架支撑 A≤40/B≤80 |
| `security.xfd` | ≤12,000 | ≤1.5 MiB（1,572,864 B） | 默认只读规则为主 |
| `interlock-policy.xfd`（可选） | ≤3,000 | ≤512 KiB（524,288 B） | 0.9 RC 若选确定性策略表则不生成，额度回收 |
| **合计硬顶（非目标值）** | **≤52,000**（无编排树则 49,000） | **≤6.5 MiB（6,815,744 B）** | 单文件分发帽 |

- **UPX 净占用第二道闸**：内置 `.xfd` + `rules.xfc` 进 slim 主包后，**UPX 压缩后合计净占用 ≤4.5 MiB（4,718,592 B）**，给 Rust 代码、Guard、序列化器与文案预留 ≥3.5 MiB UPX 后空间。CI 每次重编译用 **UPX 5.0.2 `--best --lzma`** 实测整包（硬顶仍 ≤8,388,608 B）。超 4.5 MiB 或整包超 8 MiB 时：**先把非核心资源/安全模型片段移入签名可选包 `.xfd`（同样过 R01–R18 与 sha256 清单）或缩减规则子集**，减规则后重跑 QG2（recall ≥0.90 / precision ≥0.95 不降），不达标则该域不进 `verified-auto` 并写范围表。
- **C-3 R09 语料绑定兼容（不改 C-3 字节布局）**：内置各 `.xfd` 统一填聚合语料标识 **`corpus_name: xfast-toolbox-corpus`、`corpus_version: 1.0.0`**（C-1 `tool.corpus` 合并为 `xfast-toolbox-corpus@1.0.0` 满足正则）；`corpus_commit` 填聚合语料快照 40 hex commit（或 canonical 内容哈希前 40 hex，规则写清单）；`corpus-manifest.yaml` 正文逐上游列出性能/资源/安全语料各自 40 hex commit 与 sha256。16B `schema` 统一沿用 `xfd-core-0.8`（R07 白名单不动），各模型靠 `model_id` 区分（≤32B ASCII 且匹配 `^[a-z0-9][a-z0-9.-]{2,63}$`）。C-1 `run.model` 镜像速度主模型，全量角色进 `models[]`（CR 后）。若未来坚持各域独立 `corpus_name` 须另提 S 级 CR 改 R09 映射表（非首选）。

**(4) 跨域全序三层落法（无浮点、无平局、Guard 优先于排序）**：

1. **前置 Guard（H0/H1，不是优先级竞争）**：安全硬约束/正确性（测试红、G6 安全门）与 `scope`/`forbidden_paths`/`allow_*`/VR7/硬预算越界项在进冲突 DAG **之前**直接由 Guard `rejected`（`blocked_by_scope`/`forbidden_path` 等），模型分再高也不进入 winner 比较。
2. **C-2 `conflicts` 只声明互斥与组内策略**：原 5 group / 5 policy 不动；新增 `resource_budget_guard`、`security_guard` 两组与 `prefer_conservative` 策略并配 `allOf` 组锁绑定。`precedence`（0–100 整数）保持域内 **impact 高者 `precedence` 不得低于低者** 的单调约束，不用它跨域排大小。
3. **跨域全序常量表 `CROSS_DOMAIN_TIER`**（编进 `rules.xfc`/主程序静态表，哈希随模型包清单锁定，改动走 CR）：先按 `tier_class` 定层（数值小者胜）——`0 = security_safety`（**仅**经 Guard/`security_guard` 边确认会削弱安全底线的互斥，普通低危 `advisory` 不自动获 veto）→ `1 = scope_forbidden_budget`（语义保留，正常候选已被 Guard 拒）→ `2 = user_primary_goal`（来自 C-5 `toolbox.primary_goal` ∈ `speed|resource|security` 或 CLI `--goal`（不得越过契约允许域），**缺省默认 `speed`**）→ `3 = default_resource_guard` → `4 = local_speed`。同层内按元组 **`(tier_class, impact_rank, precedence, rule_id, action_ordinal)`** 依次比较：
   - ① `tier_class` **升序**（0<1<2<3<4）；
   - ② `impact_rank` **升序**（`CRITICAL=0, HIGH=1, MEDIUM-HIGH=2, MEDIUM=3, LOW-MEDIUM=4, LOW=5`）；
   - ③ `precedence` **降序**（同 `impact_rank` 下数值大者先，不破坏单调性，CR 写死方向）；
   - ④ `rule_id` **ASCII 字节序升序**；
   - ⑤ `action_ordinal` **升序**（同规则内按目标文件相对路径字典序 + 行号升序编稳定序号）。
   - **禁用浮点 tie-break**：不用 C-2 `impact_weight` 浮点或模型 `confidence` 浮点决胜；模型只在无互斥候选间给执行先后与模板建议。
   - **败方输出**：写 `suppressed[]` 或 C-10 rejected；C-1 `suppressed.reason` 满足正则 `^[a-z][a-z0-9_.]{2,63}$`，用固定码如 `cross_domain_security_guard`、`cross_domain_user_goal`、`conflict_resource_budget`，`overruled_by` 填胜方 `rule_id`。

### E.2 T-A2：`domain` / `stack` / `language` / `run.stacks` 映射终稿

**规则激活逻辑**：C-5 `language` 仅为主语言先验（L1 实测探测栈与之冲突时**以 L1 文件/依赖事实为准并在报告记提示**）→ L1 激活栈集合 → 规则命中 =（`domain` 未被禁用）且（`stack` 与激活栈有交集；`stack: ["generic"]` 仅需契约/文件路径条件匹配）→ C-1 `run.stacks` 只投影冻结 7 值并按 **ASCII 字典序升序**输出（`uniqueItems: true`，无 `minItems` 所以 `[]` 合法）。

| 场景 / 0.8 五栈 | C-5 `language`（B3 补 `swift` 后） | C-2 `stack`（`domain` 取值） | C-1 `run.stacks` 输出（ASCII 升序） |
|---|---|---|---|
| Web 通用（`web`） | `ts`（含 JS/TS 前端）或 `mixed` | `["web"]`（Node 构建耦合可加 `"node"`） | `["web"]` |
| React / Next（`react`） | `ts` 或 `mixed` | 通用 `["react"]`；Next 专属 `["next"]`（或两者） | Next：`["next","react"]`；纯 React：`["react"]` |
| React Native / Expo | `ts` 或 `mixed` | `["react-native"]` / `["expo"]` | Expo：`["expo","react-native"]`；裸 RN：`["react-native"]` |
| SwiftUI（`swiftui`） | `swift`（过渡期内未冻结前可 `mixed` 并在 CR 注明） | SwiftUI 用 `["swiftui"]`；C-2 已有 `"swift"` 无需另加 | 激活 SwiftUI 时 `["swiftui"]`；仅非 SwiftUI Swift 命中时可输出 `[]` |
| Python（`python`） | `python` 或 `mixed` | `["python"]` | `["python"]` |
| 跨语言配置/容器/锁文件/通用秘密与依赖规则（**不新开 Go/Java/Rust 代码 L2 栈**） | `rust`/`go`/`java`/`ts`/`python`/`mixed` | Node 配置 `["node"]`、后端/库 `["backend"]`/`["database"]`、通用用 **`["generic"]`**（绝不往 `stack` 塞 `rust/go/java`） | 命中五栈标签则输出对应 7 值；纯 Rust/Go/Java 仓未命中 7 值则 **`run.stacks: []`** |

- **字段约束终稿**：C-2 `domain` 为可选枚举 `["speed","resource","security"]`，`default: "speed"`，序列化时 `speed` **省略该键**（既有规则文件字节与哈希不变）；`stack` 只做 **1 个枚举值 `generic`** 的 S 级扩充（11 → 12 值，`minItems: 1` 不变）；C-5 `project.language` 在 B3 前补 `"swift"`（其余 6 值不动，`additionalProperties:false` 不加维度键）；C-1 `run.stacks` **0 改动**，多域身份走 `models[]`/`workflow`。
- **标识符正则红线**：C-1 `findings[].rule`/`suppressed[].rule`/`overruled_by` 的 `ruleId` 正则为 `^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*){2,4}$`（比 C-2 `id` 严：必须 3–5 段且第 2 段起首字符小写字母）。新增规则 ID 统一 **3 段式 `<domain>.<subject>.<predicate>`**（如 `security.tls.verify_off`、`resource.cache.unbounded`、`speed.async.waterfall`）。`evidence.fact` 同样至少 3 段：2 段数值键 `sys.cpu_ms` **只能进 `metrics` 或 `budgets[].metric`**（pattern `{1,}` 允许 2 段），写进 `evidence.fact` 须用注册表收录的 ≥3 段键（如 `sys.cpu.time_ms`），且 `facts-v1` 收录该精确键名；C-1 MINOR CR 只把 `evidence.fact` description 从 `facts-v0` 改为 facts 注册表，不改校验 pattern。

### E.3 T-A3：无契约 `analyze` 默认输出对照

字段取值表已完整落实在 **§A-P4 裁决 1 的“无契约 `analyze` 的 C-1 精确落法”**。选型理由一句话：在封闭 4 值中 `pyagent_unavailable`/`pyagent_timeout`/`arch_mismatch` 都是假陈述，只有 **`no_runtime_metrics_imported`** 字面为真（本次确实未采集/导入运行时指标）且与 `measurement: "unavailable"` 一致、满足 `capabilities.allOf`；精确 `contract_missing` 走 stderr `W-C5-NO-CONTRACT` 与 C-10 `contract_status: "missing"`（或 CR 后默认省略的 `workflow.contract_status`），**0 字节改 C-1、不扩 `degraded_reason`**。

### E.4 T-A4：rollback 退出码矩阵与 `run_id`/`run_seq` 规范

| 调用形态 | 写盘 | 硬保护规则 | 退出码（`[CR]` 写死） |
|---|---|---|---|
| `xfast rollback <run_id>`（无 `--write`） | 否 | 严格 dry-run，目标目录 0 文件/mtime 变动；无需 C-5 契约；输出预览（恢复数/删除数/冲突清单） | 预览完成 `0`（预览中有冲突亦默认 `0` 并 stderr 明示，`--strict` 非零由 CR 定） |
| `xfast rollback <run_id> --write`（已结束、journal 闭合） | 是 | 免 `--revert-on-fail`；**全量预检** journal 链完整性 + 备份 sha256 + 当前磁盘 sha256==`post_write_sha256` 全过才动手；恢复到该 run `baseline_manifest`（非 git HEAD） | 全恢复且终态哈希==目标快照 `0`；冲突/备份损坏/不符固定 `7`；格式非法 `2`；无匹配实例 `3`（CR 定，**不占 66**） |
| `--write --revert-on-fail`（或显式 `--recover-incomplete`）恢复**未完成崩溃 journal** | 是 | 缺双旗标拒绝执行；恢复到该中断 run 启动前 `pre_tree_hash` | 成功 `0`；缺双旗标 `2`；冲突/失败 `7` |
| 新写命令发现未闭合 journal | — | 默认拒绝启动并 stderr 提示先 `xfast rollback`（不占用 `7`，避免误报回滚已失败） | 建议契约/状态拒绝码 **`64`**（由 CLI CR 写死） |

- **LIFO 天然保护**：多次运行叠加后跳过新 run 直接回滚旧 run，会因磁盘 sha256 不等于旧 run 的 `post_write_sha256` 被全量预检自动拒绝（exit 7），提示先回滚较新的 run。回滚绝不读改 `.git/**`。
- **`run_id` 格式与 preimage**：严格 `"sha256:" + 64 位小写 hex`（满足 C-1 `run.id` 正则 `^sha256:[0-9a-f]{64}$`）。哈希 preimage = 域分隔串 `"xfast/interlock/run/v1\n"` + `contract_sha256`(32B) + `pre_tree_hash`(32B) + `canonical_plan_sha256`(32B，覆盖排序后 action 列表、批次 DAG、`decision_path`、`tier_reasons`) + `model_manifest_sha256`(32B) + `enabled_adapter_set_sha256`(32B)。**preimage 绝不包含**：`run_seq`、时间戳、hostname、pid、绝对路径、随机 UUID。
- **`run_seq` 定位**：同 `run_id` 多次本地真实执行的单调递增整数（首次 1，锁内分配并 fsync 持久化），存于 `<state_dir>/runs/<64hex>/attempt-<run_seq>/`。**进 C-10 但放明确的非内容寻址元数据区**（`run_seq` ≥1 与可选相对路径），C-10 同时区分 `run_id`（内容哈希）与 `report_file_sha256`（完整文件字节 sha256，含 `run_seq` 与测量值）；C-1 侧 `run.id` 填 `run_id`，若暴露 `run_seq` 走可选 `workflow.run_seq`（CR）。撤销记录关联 `rolled_back_run_id`。

### E.5 T-A5：外部证据矩阵与 C-9 Ed25519 / Stored ZIP 终稿参数

- **外部证据逐类矩阵**：已完整收录于 **§2.4**（4 行表）。核心一句话：外部自报指标/安全结论永远只标 `imported`；`policy_only` 下外部安全结论不作 `keep` 证据；主进程自测物理指标在 `policy_only` 下可作 `measured` 但强制并列披露 `network_enforcement: "policy_only"`。安全结论文案用 `verification_status`，不标 `measured`。
- **Ed25519 精确格式（写死进 C-9）**：
  - `signature_alg: "ed25519"`（纯 RFC 8032，无预哈希包装）；签名消息为从包内读出的**原始 `manifest.json` 字节**；输出 64B 签名，`manifest.sig` 存其 **128 位小写 hex + 末尾单个 LF（共 129 字节）**，无 PEM/base64/信封。
  - `key_id` 放 `manifest.json` 必填字段内随正文受签（`hex(sha256(pubkey)[0:8])` = 16 hex 字符），验签器按 `key_id` 查内嵌 **32 字节原始根公钥表**（字节数组常量，非 DER/PEM），查不到即拒；拒绝包自带公钥。吊销列表按 `(pack_id, version, manifest_sha256)` 与 `key_id` 粒度随签名主版本内嵌或签名吊销文件发布，命中即拒装。
  - 发布侧离线签名可用已实测的 OpenSSL 3.5（`pkeyutl -sign -rawin` / `-verify -rawin`），须配**交叉互操作 fixture**（OpenSSL 签出的 `.sig` 喂给 Rust 验签器必过）。主程序验签**必须**用固定版本审计过的 crate（候选 `ed25519-compact` 或 `ed25519-dalek` 最小 verify feature 实测 `cargo bloat` 后二选一），**严禁手写曲线运算**；crate 未 vendor 过三关前保持 **BLOCKED B-1**。
- **Stored ZIP 精确规则（写死进 C-9）**：统一 `.zip` 扩展（C-9 固定 profile），`compression_method = 0`（Stored，压缩比恒 1:1 天然免疫高压缩比炸弹；D-16 体积/条目上限仍保留）；禁 Zip64、加密、数据描述符；解析 Unix mode 与 reparse 标志拒符号链接/硬链接与非普通文件/目录条目；拒非规范路径（绝对、盘符、`..`、反斜杠混用、空段、含控制字符/NUL）。包根为 `manifest.json`（≤1 MiB）与 `manifest.sig`（129B），其余文件必须在 `manifest.files` 登记相对 POSIX 路径、精确字节数与 sha256——**除 `manifest.sig` 外多任何未登记文件或缺任何登记文件一律拒装**。全部预检在 `0700` 私有临时目录完成后，原子 rename 到内容寻址缓存 `<pack_cache>/<sha256>/`（目录 `0700`，文件 `0600`/可执行 `0700`）。`--pack <dir>` 目录态是同一包的已解压形态：先验原始 `manifest.json` 字节签名，再做文件集相等性/禁链接/逐文件 sha256 校验，**多一个未登记文件同样拒用**。若未来要加 deflate 须走 C-9 S 级 CR 并重跑 QG14 炸弹测试，1.0 不开此口。

---
