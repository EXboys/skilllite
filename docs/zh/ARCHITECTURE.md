# SkillLite 项目架构文档

> **说明**：本文档与根目录 `Cargo.toml` 中 `[workspace.package]` 版本一致（当前 **v0.1.30**）。Rust 为 Cargo workspace 多 crate；Python SDK 为薄桥接层（`python-sdk/skilllite/` 下约 770 行），导出 `scan_code`、`execute_code`、`chat`、`run_skill`、`get_binary`、`artifact_put`、`artifact_get` 等。
>
> **入口与能力域**：新人可先看 **[入口与能力域一览](./ENTRYPOINTS-AND-DOMAINS.md)**，一页理清 CLI / Python / MCP / Desktop / Swarm 各对应谁、依赖哪些 crate、适用场景。

## 📋 项目概述

**SkillLite** 是一个轻量级 AI Agent Skills 执行引擎，分为两层产品：

```
┌──────────────────────────────────────────────────────────┐
│  SkillLite Agent（上层产品）                               │
│  自有 agent 框架：chat, planning, memory, tools            │
│  定位：开箱即用的 AI 助手，Core 的最佳实践                  │
│  编译：skilllite（full binary）                            │
├──────────────────────────────────────────────────────────┤
│  SkillLite Core（底层引擎）                                │
│  沙箱执行 + 安全扫描 + Skills 管理 + MCP                    │
│  定位：可被任何 agent 框架集成的安全执行引擎                 │
│  编译：skilllite-sandbox（轻量 binary）                     │
└──────────────────────────────────────────────────────────┘
```

Agent 是 Core 的第一个客户，也是最好的参考实现。

### 核心特性

- **内置原生系统级沙箱**：使用 Rust 实现的原生系统级安全隔离
- **零依赖**：单一二进制文件，毫秒级冷启动
- **本地执行**：代码和数据永不离开本机
- **LLM 无关**：兼容所有 OpenAI API 格式的 LLM 提供商
- **跨平台**：支持 macOS (Seatbelt)、Linux (Namespace + Seccomp)、Windows (WSL2 Bridge)

### 技术栈

| 组件 | 技术 |
|------|------|
| 沙箱执行器 | Rust (skilllite 二进制) |
| Python SDK | Python 3.x (python-sdk) |
| macOS 沙箱 | Seatbelt (sandbox-exec) |
| Linux 沙箱 | Namespace + Seccomp (bubblewrap / firejail) |
| Windows 沙箱 | WSL2 桥接 |

### 核心场景

| 场景 | 说明 | 用户 |
|------|------|------|
| **被集成** | AI 框架需要安全执行不可信代码时，嵌入 SkillLite Core | 框架开发者、IDE 厂商 |
| **Skills 生态** | 标准化 AI 工具的打包（SKILL.md）、分发、安全执行 | Skills 开发者 |
| **安全合规** | 证明 AI 执行的代码不泄露数据、不破坏系统 | 企业 AI 团队 |
| **开箱即用** | `skilllite chat` 完整 agent 体验 | 终端开发者 |

---

## 🏗️ 项目结构

Rust 采用 **Cargo workspace** 多 crate 架构，职责按 crate 拆分，依赖方向为 Core → 上层。

### Workspace 与 Crate 一览

```
skillLite/
├── Cargo.toml                     # Workspace 配置 (members: skilllite, crates/*)
│
├── skilllite/                     # 主二进制 ( thin 入口，仅 CLI 分发)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                # 入口
│       ├── lib.rs
│       ├── error.rs               # skilllite::Error（thiserror；依赖层 anyhow 经 Other 收敛）
│       ├── cli.rs                 # 命令行参数
│       ├── protocol.rs            # 协议定义
│       ├── command_registry.rs    # 命令注册与分发
│       ├── stdio_rpc.rs           # Stdio JSON-RPC (skill 执行)
│       ├── mcp/                   # MCP 协议服务器
│       │   ├── mod.rs
│       │   ├── tools.rs
│       │   ├── handlers.rs
│       │   └── scan.rs
│       ├── dispatch/              # 命令分发到 skilllite-commands + 入口层 HTTP 宿主（启用 feature 时含 artifact/channel/gateway）
│       │   ├── mod.rs
│       │   ├── execute.rs
│       │   ├── skill.rs
│       │   ├── artifact.rs
│       │   └── protocol.rs
│       └── bin/
│           └── skilllite-sandbox.rs  # 轻量 binary (仅 sandbox+core)
│
├── crates/
│   ├── skilllite-core/            # 核心库：配置、路径、Skill 元数据、协议
│   │   └── src/
│   │       ├── config/            # 环境变量加载、schema (LlmConfig 等)
│   │       ├── paths.rs           # 数据根、chat 根
│   │       ├── path_validation.rs # 路径校验 (防越权)
│   │       ├── error.rs           # 结构化错误 (PathValidationError)
│   │       ├── skill/             # SKILL.md 解析、manifest、dependency_resolver
│   │       ├── scan_cache.rs
│   │       ├── planning.rs
│   │       └── protocol.rs
│   │
│   ├── skilllite-fs/              # 文件系统：读/写/grep/search_replace/atomic_write
│   │
│   ├── skilllite-sandbox/         # 沙箱执行 (核心安全)
│   │   └── src/
│   │       ├── runner.rs          # SandboxLevel, SandboxConfig, ResourceLimits
│   │       ├── common.rs          # 内存监控等
│   │       ├── macos.rs           # macOS Seatbelt
│   │       ├── linux.rs           # Linux Namespace + Seccomp
│   │       ├── windows.rs         # WSL2 桥接
│   │       ├── seatbelt.rs
│   │       ├── seccomp.rs
│   │       ├── network_proxy/      # HTTP/SOCKS5 代理、配置、隧道、管理
│   │       ├── bash_validator.rs  # Bash 命令校验 (BashValidationError)
│   │       ├── move_protection.rs
│   │       ├── env/               # RuntimePaths 构建
│   │       └── security/          # 静态扫描、规则、dependency_audit
│   │
│   ├── skilllite-executor/        # 会话、对话记录、记忆 (executor feature)
│   │   └── src/
│   │       ├── error.rs           # ExecutorError
│   │       ├── session.rs
│   │       ├── transcript.rs
│   │       ├── memory.rs          # BM25，可选 sqlite-vec 向量
│   │       ├── plan.rs
│   │       └── rpc.rs
│   │
│   ├── skilllite-evolution/       # 自进化：prompts、memory、skills 反馈与演化
│   │
│   ├── skilllite-agent/           # Agent 循环 (agent feature)
│   │   └── src/
│   │       ├── agent_loop/        # mod + planning / execution / reflection / helpers
│   │       ├── chat.rs
│   │       ├── chat_session.rs
│   │       ├── llm/
│   │       ├── prompt.rs
│   │       ├── task_planner.rs
│   │       ├── skills/
│   │       ├── extensions/        # registry, builtin (file_ops, run_command 等)
│   │       └── rpc.rs             # Agent RPC (JSON-Lines 事件流)
│   │
│   ├── skilllite-commands/        # CLI 命令实现
│   │   └── src/
│   │       ├── execute.rs         # run_skill, exec_script, bash_command
│   │       ├── scan.rs            # walkdir 递归 + rayon 并行分析
│   │       ├── security.rs
│   │       ├── skill/             # add, remove, list, show, verify
│   │       ├── ide.rs
│   │       ├── init.rs
│   │       ├── env.rs
│   │       ├── reindex.rs
│   │       ├── evolution.rs
│   │       ├── quickstart.rs
│   │       └── planning_rules_gen.rs
│   │
│   ├── skilllite-swarm/           # P2P 组网 (mDNS、任务路由，swarm feature)
│   │
│   ├── skilllite-artifact/        # ArtifactStore 实现：本地目录（agent 默认）、可选 HTTP 服务端/客户端
│   │
│   └── skilllite-channel/         # 出站消息（企微、钉钉、飞书、Telegram、Discord、WhatsApp）。入站 webhook MVP 仍保持轻量（`skilllite channel serve`）；统一宿主优先走 `skilllite gateway serve`。本阶段仍无独立 `skilllite-gateway` crate。
│
├── skilllite-assistant/           # 独立 Tauri 2 + React 桌面项目（非 workspace crate）。薄客户端，通过已发布 skilllite 二进制通信（L1 agent-rpc + L2 CLI --json）。
│   ├── vite.config.ts             # 唯一 Vite 配置（勿再并列 vite.config.js；见该项目 README）
│   └── src-tauri/                 # cargo build --manifest-path skilllite-assistant/src-tauri/Cargo.toml
│
├── python-sdk/                    # Python SDK (薄桥接层)
│   ├── pyproject.toml             # 包配置 (v0.1.30, 零运行时依赖)
│   └── skilllite/
│       ├── __init__.py            # 对外导出（核心 API + artifact 辅助）
│       ├── api.py                 # 核心 API (subprocess 调用 skilllite 二进制)
│       ├── artifacts.py           # artifact_put / artifact_get（OpenAPI v1 HTTP，标准库 urllib）
│       ├── binary.py              # 二进制管理 (bundled/PATH 解析)
│       ├── cli.py                 # CLI 入口 (转发到 binary)
│       └── ipc.py                 # IPC 客户端
│
├── langchain-skilllite/           # LangChain 适配器（独立包，当前 pyproject 版本见该目录）
│   └── langchain_skilllite/
│       ├── core.py                # SkillManager, SkillInfo
│       ├── tools.py               # SkillLiteTool, SkillLiteToolkit
│       └── callbacks.py           # 回调处理器
│
├── benchmark/                     # 性能测试
│   ├── benchmark_runner.py        # 性能基准 (冷启动/高并发)
│   ├── security_vs.py             # 安全性对比测试
│   └── security_detailed_vs.py    # 详细安全对比
│
├── .skills/                       # Skills 目录 (示例技能)
│   ├── agent-browser/             # 浏览器自动化
│   ├── calculator/                # 计算器
│   ├── csdn-article/             # CSDN 文章
│   ├── data-analysis/            # 数据分析
│   ├── frontend-design/          # 前端设计
│   ├── http-request/             # HTTP 请求
│   ├── nodejs-test/              # Node.js 测试
│   ├── skill-creator/            # Skill 创建器
│   ├── text-processor/           # 文本处理
│   ├── weather/                  # 天气查询
│   ├── writing-helper/           # 写作助手
│   └── xiaohongshu-writer/       # 小红书写作
│
├── .skilllite/                    # 项目级 SkillLite 元数据
│   └── wiki/                      # Repo Wiki：纯 Markdown，不使用 SQLite
│
├── tutorials/                     # 教程示例
├── test/                          # 集成测试
├── tests/                         # 额外测试
├── scripts/                       # 构建脚本
├── docs/                          # 文档 (中英文)
│   ├── zh/                        # 中文文档
│   └── en/                        # 英文文档
│
├── install.sh                     # Unix 安装脚本
├── install.ps1                    # Windows 安装脚本
├── simple_demo.py                 # 完整示例
└── README.md                      # 项目说明
```

---

## 🔐 核心模块详解

### 1. Crate 依赖关系与架构

```
skilllite (主二进制)
  ├── skilllite-commands
  │     ├── skilllite-core, skilllite-fs, skilllite-sandbox
  │     └── skilllite-agent (agent feature)
  │           ├── skilllite-core, skilllite-evolution, skilllite-fs
  │           ├── skilllite-sandbox, skilllite-executor
  │           └── skilllite-executor → skilllite-core, skilllite-fs
  ├── skilllite-swarm (swarm feature) → skilllite-core
  ├── skilllite-artifact → skilllite-core（agent 仅 `local`；主 `skilllite` 二进制默认启用 `artifact_http`，依赖 `local`+`server`）
  ├── skilllite-channel            # 独立 crate（无 `skilllite-*` path 依赖）；出站适配；入站 webhook MVP 为 `skilllite channel serve`；统一宿主在主二进制中通过 `skilllite gateway serve` 提供
  └── skilllite-core (根)

skilllite-assistant（Tauri 桌面 — 仓库根目录独立项目 `skilllite-assistant/`）
  └── 仅子进程 → 已发布或本地构建的 skilllite 二进制（agent-rpc + CLI --json）

执行链（CLI）：CLI/MCP/stdio_rpc → skilllite-commands → skilllite-agent → skilllite-executor → skilllite-sandbox → skilllite-core
执行链（Desktop）：Tauri → bridge → 仅 {L1 agent-rpc | L2 skilllite --json | L3 工作区文件}。

详见 [Assistant 可拆仓架构](./ASSISTANT-SPLIT-ARCHITECTURE.md)（L1/L2/L3、阶段 P0–P5、拆仓检查清单）。
可选加速：引擎仓 `skilllite-services`（供 CLI/守护进程）；拆仓时 Assistant 不得 path 依赖该 crate。

Core 不依赖上层；Agent 是 Core 的客户。
```

**CI / 本地检查**：仓库根目录 `deny.toml` 使用 [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) 的 `bans` 规则，限制各 `skilllite-*` 工作区 crate 之间**直接依赖**的方向（规则与 `spec/architecture-boundaries.md` 一致）。CI 在每个 PR 上对 **root workspace 与 Desktop manifest 各跑一次**：

```bash
cargo deny check bans
cargo deny --manifest-path skilllite-assistant/src-tauri/Cargo.toml check bans
```

Desktop 项目因 Tauri 平台 GUI 工具链原因被 root workspace 排除。deny 仍校验其没有 `skilllite-*` path 依赖。

**Feature Flags**：

| Feature | 包含 crate | 编译目标 |
|---------|-----------|---------|
| `sandbox` (默认) | skilllite-sandbox | 沙箱核心 |
| `audit` (默认) | dependency_audit (OSV API) | 供应链审计 |
| `executor` | skilllite-executor | 会话、对话、记忆 |
| `agent` (默认) | skilllite-agent | chat、planning、extensions |
| `sandbox_binary` | skilllite-sandbox + skilllite-core | skilllite-sandbox 轻量 binary |
| `memory_vector` | sqlite-vec | 可选语义搜索 |
| `swarm` | skilllite-swarm | P2P 组网 |
| `artifact_http`（默认） | skilllite-artifact（主二进制为 `local` + `server`） | 按 run 作用域的 artifact HTTP（`skilllite artifact-serve`；**监听**需 `SKILLLITE_ARTIFACT_SERVE_ALLOW=1`） |
| `gateway`（默认） | 入口层 Axum 宿主 + `skilllite-artifact` + channel webhook 路由 | 统一 HTTP 宿主（`skilllite gateway serve`；**监听**需 `SKILLLITE_GATEWAY_SERVE_ALLOW=1`） |

**Artifact 实现（`skilllite-artifact`）**：

- Crate：`skilllite-artifact`（仅依赖 `skilllite-core`）。Feature：`local`（文件系统）、`server`（Axum）、`client`（阻塞 HTTP 客户端）。
- **`skilllite-agent`** 依赖 `skilllite-artifact` 时使用 `default-features = false, features = ["local"]`，避免 agent crate 默认引入 Axum。
- **`skilllite` 主二进制**默认启用 `artifact_http`，依赖 `features = ["local", "server"]`，因此 `artifact-serve` 子命令会编入；实际**监听**仍需 `SKILLLITE_ARTIFACT_SERVE_ALLOW=1`。
- 同一主二进制也新增了**`skilllite gateway serve`** 这一统一宿主入口。本阶段它提供 `GET /health`、复用入站 webhook MVP（`POST /webhook/inbound`），并可通过 `--artifact-dir` 选择性挂载 artifact 路由。
- 独立的 `skilllite artifact-serve` 与 `skilllite channel serve` 仍保留为兼容入口；若希望用**一个常驻进程**托管这两类 HTTP 面，优先使用 gateway。
- OpenAPI（HTTP）：[`docs/openapi/artifact-store-http-v1.yaml`](../openapi/artifact-store-http-v1.yaml)。
- 集成方可用 `artifact_router` 暴露 `GET`/`PUT`，或由其他语言按同一 OpenAPI 调用。
- `run_artifact_http_server` 在未配置 bearer 时：**非回环**绑定默认**拒绝**，除非 `SKILLLITE_ARTIFACT_HTTP_ALLOW_INSECURE_NO_AUTH=1`（仍会打高噪声警告）；**仅回环**则**警告**后继续。可选 `SKILLLITE_ARTIFACT_HTTP_REQUIRE_AUTH=1` 强制回环也必须带 token — 见 [`ENV_REFERENCE.md`](./ENV_REFERENCE.md)。
- HTTP `PUT` 请求体上限为 **`MAX_ARTIFACT_BODY_BYTES`（64 MiB）**（Axum `DefaultBodyLimit`），超限返回 **413**。crate 提供 `skilllite_artifact::Error` / `skilllite_artifact::Result` 用于 `run_artifact_http_server` 与 `HttpArtifactStore::try_new`（含 `Other(#[from] anyhow::Error)`，符合工作区约定）。

**编译目标**：
- `cargo build -p skilllite`：全量产品（`gateway serve`、`artifact-serve`、`channel serve` 均已编入；各自**监听**仍需显式门控）
- `cargo build -p skilllite --no-default-features --features sandbox_binary`：skilllite-sandbox 轻量 binary

### 2. 沙箱模块 (skilllite-sandbox)

#### 2.1 沙箱安全级别 (`crates/skilllite-sandbox/src/runner.rs`)

```rust
pub enum SandboxLevel {
    Level1,  // 无沙箱 - 直接执行，无隔离
    Level2,  // 仅沙箱隔离 (macOS Seatbelt / Linux namespace + seccomp)
    Level3,  // 沙箱隔离 + 静态代码扫描 (默认)
}
```

#### 2.2 SandboxConfig（解耦 sandbox ↔ skill）

```rust
pub struct SandboxConfig {
    pub name: String,
    pub entry_point: String,
    pub language: String,
    pub network_enabled: bool,
    pub network_outbound: Vec<String>,
    pub uses_playwright: bool,
}
```

sandbox 不依赖 skilllite-core 的 skill 模块，改为接收 `SandboxConfig`，由 skilllite-commands 从 `SkillMetadata` 构造。

#### 2.3 RuntimePaths（解耦 sandbox ↔ env）

```rust
pub struct RuntimePaths {
    pub python: PathBuf,
    pub node: PathBuf,
    pub node_modules: PathBuf,
    pub env_dir: PathBuf,
}
```

sandbox 接收 `RuntimePaths`，由 `skilllite-sandbox::env::builder` 或 skilllite-commands 调用方构造。

#### 2.4 资源限制 (`runner.rs`)

```rust
pub struct ResourceLimits {
    pub max_memory_mb: u64,   // 默认 256MB
    pub timeout_secs: u64,    // 默认 30 秒
}
```

**环境变量**：
- 沙箱相关变量**统一走 config**（`SandboxEnvConfig::from_env()`）；使用 `SKILLLITE_*`（旧名 `SKILLBOX_*` 仍接受）：
- `SKILLLITE_SANDBOX_LEVEL`: 沙箱级别 (1/2/3)
- `SKILLLITE_MAX_MEMORY_MB`: 最大内存限制
- `SKILLLITE_TIMEOUT_SECS`: 执行超时
- `SKILLLITE_AUTO_APPROVE`: 自动批准危险操作

#### 2.5 macOS 沙箱实现 (`skilllite-sandbox/macos.rs`)

**核心技术**: 使用 macOS 的 `sandbox-exec` 和 Seatbelt 配置文件

**执行流程**：
1. 检查是否禁用沙箱 (`SKILLLITE_NO_SANDBOX`)
2. 启动网络代理（如果启用网络且有域名白名单）
3. 生成 Seatbelt 配置文件（限制文件系统、网络访问）
4. 使用 `sandbox-exec` 启动子进程
5. 监控内存使用和执行时间
6. 超限时终止进程

#### 2.6 Linux 沙箱实现 (`skilllite-sandbox/linux.rs`)

**沙箱工具优先级**：bubblewrap (bwrap) → firejail。若二者不可用或执行失败，**默认拒绝执行**（与 Windows 在隔离不足时失败对齐）。仅当设置 `SKILLLITE_ALLOW_LINUX_NAMESPACE_FALLBACK=1` 时，才允许退回到 **弱隔离**（PID/UTS/网络命名空间，无 bwrap 级文件系统隔离），并写入安全事件日志（`security_sandbox_fallback` / `linux_namespace_fallback`）。

**Bubblewrap 隔离**：
- `--unshare-all`：取消共享所有命名空间
- 最小文件系统挂载（只读 /usr, /lib, /bin）
- Skill 目录只读挂载
- 网络隔离（默认 `--unshare-net`，启用时 `--share-net` 通过代理过滤）
- Seccomp BPF 过滤器阻止 AF_UNIX socket 创建

#### 2.7 Windows 沙箱实现 (`skilllite-sandbox/windows.rs`)

通过 WSL2 桥接实现沙箱功能。

#### 2.8 网络代理 (`skilllite-sandbox/network_proxy/`)

提供 HTTP 和 SOCKS5 代理，用于域名白名单过滤。当 skill 声明了网络访问但限制了出站域名时，代理会拦截非白名单请求。

#### 2.9 静态代码扫描 (`skilllite-sandbox/security/`)

安全扫描模块包含以下文件：

| 文件 | 职责 |
|------|------|
| `scanner.rs` | 扫描器主逻辑 (ScriptScanner) |
| `rules.rs` | 安全规则定义和匹配 |
| `types.rs` | 安全类型定义 |
| `policy.rs` | 运行时安全策略 (路径/进程/网络) |
| `default_rules.rs` | 默认规则实现 |
| `default_rules.yaml` | 可配置的规则文件 |
| `dependency_audit/` | 供应链漏洞扫描 (OSV API, 需要 audit feature) |

**安全问题类型** (`security/types.rs`)：
```rust
pub enum SecurityIssueType {
    FileOperation,      // 文件操作
    NetworkRequest,     // 网络请求
    CodeInjection,      // 代码注入 (eval, exec)
    MemoryBomb,         // 内存炸弹
    ProcessExecution,   // 进程执行
    SystemAccess,       // 系统访问
    DangerousModule,    // 危险模块导入
}

pub enum SecuritySeverity {
    Low,
    Medium,
    High,
    Critical,
}
```

#### 2.10 其他安全模块

| 模块 | 职责 |
|------|------|
| `bash_validator.rs` | Bash 命令安全验证 (BashValidationError) |
| `move_protection.rs` | 文件移动保护 |
| `seatbelt.rs` | macOS 强制拒绝路径和 Seatbelt profile |

#### 2.11 订阅目录运行 (`skilllite-sandbox/agent_run`)

`skilllite_sandbox::run` 是技能 `execute()` 之外的另一条路径，二者互不调用。`runtime` 为 `claude`（默认）时复制 `account_dir/.claude`；为 `codex` 时复制 `account_dir/.codex`。它锁住订阅目录。传了 `https_proxy` 时，出网限制到该代理；没传时可以启动，出网不按代理收口。`require_proxy`（命令行 `--require-proxy`，或 `SKILLLITE_AGENT_SANDBOX_REQUIRE_PROXY=1`）打开后，没有代理就不启动。工作目录原位可写，运行结束后只删除临时家目录。Codex 会把刷新后的 `auth.json` 写回订阅目录，而且只写这个普通文件。stdout 里 `sk-` 开头的密钥会变成 `[redacted]`，包括 `sk-ant-` 和 `sk-proj-`。

Linux 使用单独的 `bwrap` 参数：用户、PID、UTS、IPC 命名空间，不含 `--unshare-all` 和 `--unshare-net`。代理允许项是一条 nftables `socket cgroupv2` 规则：匹配路径是该 cgroup 相对 `/sys/fs/cgroup` 的完整路径，level 是这段路径的层数。只写叶子目录名不会被安装。装不上就拒绝启动。macOS 使用单独的 Seatbelt profile。当前 `sandbox-exec` 只能把本机代理写成 `localhost:<端口>`，非本机地址会拒绝启动。macOS 上读范围保持放开，否则动态链接器起不来；写只允许临时家目录和工作目录。技能路径的断网、短超时和 seccomp 保持不变。

命令名先在宿主机解析成绝对路径再执行，并把该目录加进沙箱 `PATH`。默认命令：`claude` 是 `claude -p … --output-format stream-json --verbose --permission-mode dontAsk`；`codex` 是 `codex exec --json --dangerously-bypass-approvals-and-sandbox …`。Codex 自带沙箱在 bwrap 或 Seatbelt 里起不来，所以关掉，改由外层沙箱限制写路径和代理。命令行入口是 `skilllite agent-sandbox`（`skilllite-sandbox` 二进制同样提供）。号池、用户绑定和 SSE 不在本仓库。

---

### 3. 执行器模块 (skilllite-executor)

> 需要 `executor` feature，提供会话、对话记录、记忆存储。

| 模块 | 职责 |
|------|------|
| `session.rs` | 会话生命周期管理 |
| `transcript.rs` | 对话记录持久化 |
| `memory.rs` | 内存存储 (BM25 检索，可选 sqlite-vec 向量搜索) |
| `rpc.rs` | Executor RPC 接口 |

**数据存储路径**：`~/.skilllite/`（聊天记录、会话数据、内存索引）

---

### 4. Agent 模块 (skilllite-agent)

> 需要 `agent` feature（默认启用），提供 chat、planning、tools 等 Agent 能力。

#### 4.1 核心模块

| 模块 | 职责 |
|------|------|
| `chat.rs` | CLI 聊天入口（单次 `--message` / 交互式 REPL） |
| `agent_loop/` | Agent 主循环（`mod` 编排；`planning` / `execution` / `reflection` / `helpers` 子模块） |
| `llm/` | LLM HTTP 客户端（OpenAI 兼容 API、Claude Native API，流式/非流式） |
| `chat_session.rs` | 聊天会话管理 |
| `prompt.rs` | 系统提示词构建 |
| `skills/` | Skill 加载、执行与工具定义生成 |
| `rpc.rs` | Agent RPC 服务器（JSON-Lines 事件流协议） |
| `task_planner.rs` | 任务规划器 |
| `planning_rules.rs` | 规划规则配置 |
| `types.rs` | Agent 类型定义 |
| `mcp_client/` | 出站 MCP：按 `AgentConfig.mcp_servers` / `SKILLLITE_MCP_SERVERS_JSON` 连接 stdio MCP，`tools/list` 合并进 `ExtensionRegistry`，工具名前缀 `mcp__…`；`SKILLLITE_AGENT_MCP_CLIENT=0` 可全局关闭 |

#### 4.2 长文本处理 (`long_text/`)

自动检测和处理超长文本输出，避免 LLM 上下文溢出。

#### 4.3 工具扩展系统 (`extensions/`)

**注册表模式**（编译时注册）：

```rust
registry.register(builtin::file_ops::tools());
registry.register(builtin::run_command::tools());
registry.register(memory::tools());
// 新增工具 = 加一行注册，不改 agent_loop
```

**内置工具** (`extensions/builtin/`)：

| 文件 | 工具 |
|------|------|
| `file_ops.rs` | read_file, write_file, search_replace, list_directory, file_exists |
| `run_command.rs` | run_command（带危险命令检测和用户确认） |
| `output.rs` | write_output, list_output |
| `preview.rs` | preview_server（内置 HTTP 文件服务器） |
| `chat_data.rs` | chat_history, chat_plan, update_task_plan |

工作区文件工具会逐段解析路径。`read_file`、`write_file`、`search_replace` 和 `insert_lines` 会拒绝目标离开工作区的符号链接，包括会在工作区外创建文件的悬空符号链接。`grep_files` 和 `list_directory` 不会跟随离开当前目录的符号链接。指向工作区内部的符号链接仍然可用。

**内存工具** (`extensions/memory.rs`)：

| 工具 | 说明 |
|------|------|
| `memory_search` | 搜索历史对话记忆 |
| `memory_write` | 写入新记忆 |
| `memory_list` | 列出所有记忆 |

**进化抽取知识**（工作区 `memory/evolution/`）：五维目录下按月分卷 `YYYY-MM.md`；每次 Memory 进化写入后，引擎会重算 **`YYYY-MM.rollup.md`** 去重汇总（分卷正文仍按次追加保留）。汇总卷与其他 evolution 正文一样参与 BM25 索引。

#### 4.4 项目 Repo Wiki (`.skilllite/wiki/`)

`skilllite wiki` 提供纯 Markdown 项目知识库命令：

| 命令 | 说明 |
|------|------|
| `skilllite wiki init` | 初始化或修复 `.skilllite/wiki/` 骨架 |
| `skilllite wiki ingest <path>` | 将本地文件写入 `raw/`，默认自动 compile（`--no-compile` 跳过刷新） |
| `skilllite wiki compile` | 手动将 `raw/` 来源编译成带 source fingerprint 的 `wiki/` 文章 |
| `skilllite wiki status` | 只读报告 stale、uncompiled、missing-source 和 up-to-date 状态 |
| `skilllite wiki record-lesson` | 将用户确认后的 chat/Assistant 经验和优化经验写入 `raw/` 并自动 compile |
| `skilllite wiki query "<question>"` | 只搜索 wiki Markdown；默认查询前刷新过期来源，可用 `--no-compile` 跳过；`--quick` 查索引，`--deep` 查全部 Markdown |
| `skilllite wiki lint` | 校验必需文件、索引、frontmatter schema、来源引用和 Markdown 链接 |

编译后的文章会在 Markdown frontmatter 中记录 source fingerprint。这样 `status` 和 `query` 可以在不使用 SQLite、也不开后台 watcher 的情况下检测 `raw/` 来源是否变化。

Agent chat 和 Desktop Assistant 在 replan 或重复工具失败后会收到结构化 `wiki_update_suggestion`。该信号只用于提示；用户确认后通过 `skilllite wiki record-lesson` 写入 Markdown 到 `raw/`，并复用 compile 流程。记录内容使用 `What Happened`、`Root Cause`、`Optimization`、`Next Time` 结构，不保存完整聊天记录。

---

### 5. MCP 模块 (skilllite/mcp/)

**MCP (Model Context Protocol) 服务器**：JSON-RPC 2.0 over stdio

**提供 5 个工具**：

| 工具 | 说明 |
|------|------|
| `list_skills` | 列出所有已安装的 skills |
| `get_skill_info` | 获取 skill 详细信息 |
| `run_skill` | 执行 skill（带安全扫描两阶段确认） |
| `scan_code` | 扫描代码安全性 |
| `execute_code` | 执行代码（带安全扫描两阶段确认） |

**两阶段确认机制**：先扫描（scan），用户确认后再执行（confirm）。扫描结果缓存 TTL 300 秒。

---

### 6. Stdio RPC 模块 (skilllite/stdio_rpc.rs)

**技能执行 stdio RPC**：JSON-RPC 2.0 over stdio（一行一个请求）

使用 rayon 线程池处理并发请求，支持方法：`run`, `exec`, `bash`, `scan`, `validate`, `info` 等。

与 `agent::rpc` 分离——后者专用于 Agent Chat 流式事件。

---

### 7. Python SDK (python-sdk)

> **说明**：Python SDK 为薄桥接层，**零 PyPI 运行时依赖**。沙箱/chat 类 API 通过 subprocess（或 IPC）调用 skilllite 二进制；**Artifact** 使用标准库 `urllib` 访问 HTTP API（`skilllite artifact-serve` 且 **`SKILLLITE_ARTIFACT_SERVE_ALLOW=1`**，或任意兼容实现）。

**模块与职责**：

| 模块 | 职责 |
|------|------|
| `api.py` | `scan_code`、`execute_code`、`chat`、`run_skill`，通过 subprocess 调用 skilllite 二进制 |
| `artifacts.py` | `artifact_put`、`artifact_get` — 按 run 作用域的 Artifact HTTP（OpenAPI v1）客户端 |
| `binary.py` | 二进制管理：`get_binary`、bundled/PATH 解析 |
| `cli.py` | CLI 入口，转发到 binary |
| `ipc.py` | IPC 客户端，与 `skilllite serve` 守护进程通信 |

**导出 API**：`scan_code`、`execute_code`、`chat`、`run_skill`、`get_binary`、`artifact_put`、`artifact_get`、`ArtifactHttpError`、`parse_listen_line`

**程序化 Agent**：使用 `skilllite chat --message` 或 `api.chat()` 调用 Rust Agent 循环。

---

### 8. LangChain 集成 (langchain-skilllite)

> 独立包 `pip install langchain-skilllite`；版本以 `langchain-skilllite/pyproject.toml` 为准（与主仓库 `skilllite` PyPI 包解耦发布）。已作为外部 `SkillLiteTool` 列入 LangChain 官方 [Python 集成目录](https://docs.langchain.com/oss/python/integrations/providers/all_providers)（[文档 PR #5347](https://github.com/langchain-ai/docs/pull/5347)），不是 LangChain 一等组件。

| 模块 | 职责 |
|------|------|
| `core.py` | SkillManager, SkillInfo — Skill 扫描和管理 |
| `tools.py` | SkillLiteTool, SkillLiteToolkit — LangChain 工具适配 |
| `callbacks.py` | 回调处理器 |

**依赖**（见该包 `pyproject.toml`）：`langchain-core>=0.3.0`，`skilllite>=0.1.8`

---

### 9. Skill 元数据解析 (`skilllite-core/skill/`)

#### 9.1 SKILL.md 格式

```yaml
---
name: my-skill
description: A skill that does something useful.
license: Apache-2.0
compatibility: Requires Python 3.x with pandas library, network access
metadata:
  author: example-org
  version: "1.0"
---
```

**字段说明**（遵循 Claude Agent Skills 规范）：

| 字段 | 必需 | 说明 |
|------|------|------|
| `name` | 是 | 技能名称，最多 64 字符，仅小写字母、数字和连字符 |
| `description` | 是 | 技能描述，最多 1024 字符 |
| `license` | 否 | 许可证名称或引用 |
| `compatibility` | 否 | 环境要求，最多 500 字符（用于推断网络权限、语言和依赖） |
| `metadata` | 否 | 额外元数据（author、version 等） |
| `allowed-tools` | 否 | 预批准的工具列表（实验性） |

#### 9.2 从 `compatibility` 字段推断配置

1. **网络权限**：包含 "network"、"internet"、"http"、"api"、"web" → 启用网络访问
2. **语言检测**：Python / Node / JavaScript / bash / shell
3. **依赖管理**：自动从 compatibility 提取已知包名并安装

#### 9.3 自动检测入口点

```rust
fn detect_entry_point(skill_dir: &Path) -> Option<String> {
    // 优先级: main.py > main.js > main.ts > main.sh
    // 然后: index.* > run.* > entry.* > app.* > cli.*
    // 最后: 如果只有一个脚本文件，使用它
}
```

#### 9.4 依赖解析 (`dependency_resolver.rs`)

独立的依赖解析器，支持从 SKILL.md 和 compatibility 字段自动解析、安装 Python/Node 依赖。

#### 9.5 OpenClaw / ClawHub 兼容 (`openclaw_metadata.rs`)

SkillLite 按 [clawhub/skill-format.md](https://github.com/openclaw/clawhub/blob/main/docs/skill-format.md)
解析 OpenClaw / ClawHub 的 `metadata` 扩展。别名 `metadata.openclaw`、
`metadata.clawdbot`、`metadata.clawdis` 均被识别；当同时出现时，**优先使用
带有可合并字段的第一个块**，其中 `openclaw` 优先于后续别名。

下列字段会被合并进既有的 `compatibility` 文本，使下游的语言 / 网络 / 能力
推断逻辑无需改动即可继续工作：

- `requires.bins`、`requires.anyBins`、`requires.env`、`requires.config`
- `primaryEnv`、`os`、`skillKey`、`always`
- `install[]`（以人类可读摘要形式渲染，例如
  `OpenClaw declared installs: brew:jq; node:typescript`）

此外，`install[]` 还被结构化暴露在 `SkillMetadata.openclaw_installs`，
由 `deps::detect_dependencies` 和演化路径的 `env_helper` 直接消费：

| Install `kind`    | SkillLite 处理方式                                              |
|-------------------|-----------------------------------------------------------------|
| `node`            | 加入 npm 包列表（沿用既有安装管线）                              |
| `uv`              | 加入 pip 包列表（沿用既有安装管线）                              |
| `brew`、`go`      | 写入 `compatibility` 文本并以 `info` 级别记录；**不自动安装**     |
| 其它 `kind`       | 以 `warn` 级别记录；**不自动安装**                                |

`brew` / `go` 与未知 `kind` 故意不执行：SkillLite 沙箱内不包含宿主包
管理器，自动运行它们会越过沙箱安全边界、修改宿主状态。

---

## 🔄 执行流程

### 完整执行流程

```
用户输入
    ↓
skilllite chat / api.chat() / skilllite chat --message
    ↓
Rust Agent (skilllite 二进制)
    ↓
┌─────────────────────────────────────┐
│ 1. 生成系统提示词 (含 Skill 信息)    │
│ 2. 调用 LLM                         │
│ 3. 解析工具调用                      │
│ 4. 执行工具 (内置工具 / Skill)      │
│ 5. 返回结果给 LLM                   │
│ 6. 重复直到完成或达到最大迭代次数    │
└─────────────────────────────────────┘
    ↓
Rust Sandbox.execute()
    ↓
┌─────────────────────────────────────┐
│ 1. 解析 SKILL.md 元数据             │
│ 2. 设置运行时环境 (RuntimePaths)     │
│ 3. Level 3: 静态代码扫描            │
│ 4. Level 2+: 启动系统级沙箱         │
│ 5. 执行脚本                         │
│ 6. 监控资源使用                      │
│ 7. 返回结果                         │
└─────────────────────────────────────┘
    ↓
返回执行结果
```

### CLI 命令一览

```bash
# 执行类
skilllite run <skill_dir> '<input_json>'       # 运行 Skill
skilllite exec <skill_dir> <script> '<json>'   # 直接执行脚本
skilllite bash <skill_dir> '<command>'         # 执行 Bash 命令
skilllite agent-sandbox --account-dir <dir> --work-dir <dir> --prompt <text> [--runtime claude|codex] [--https-proxy <url>] [--require-proxy true]

# 扫描类
skilllite scan <skill_dir>                     # 扫描 Skill
skilllite validate <skill_dir>                 # 验证 Skill
skilllite info <skill_dir>                     # 显示 Skill 信息
skilllite security-scan <script_path>          # 安全扫描
skilllite dependency-audit <skill_dir>         # 供应链审计

# Agent 类 (agent feature)
skilllite chat                                 # 交互式聊天
skilllite chat --message "..."                 # 单次对话
skilllite quickstart                           # 快速开始
skilllite agent-rpc                            # Agent RPC 服务器

# 管理类
skilllite add <source>                         # 添加 Skill
skilllite remove <skill_name>                  # 移除 Skill
skilllite list                                 # 列出所有 Skills
skilllite show <skill_name>                    # 显示 Skill 详情
skilllite list-tools                           # 列出工具定义

# 服务类
skilllite serve                                # IPC daemon (stdio JSON-RPC)
skilllite artifact-serve                       # 按 run 的 artifact HTTP（监听需 SKILLLITE_ARTIFACT_SERVE_ALLOW=1）
skilllite mcp                                  # MCP 协议服务器

# IDE 集成
skilllite init-cursor                          # 初始化 Cursor 集成
skilllite init-opencode                        # 初始化 OpenCode 集成

# 维护类
skilllite init                                 # 项目初始化
skilllite clean-env                            # 清理缓存环境
skilllite reindex                              # 重新索引 Skills
```

---

## 📦 Skill 结构

### 标准 Skill 目录结构

```
my-skill/
├── SKILL.md           # 必需：元数据和说明文档（包含依赖声明）
├── scripts/           # 脚本目录
│   └── main.py        # 入口脚本
├── references/        # 可选：参考文档
│   └── api-docs.md
└── assets/            # 可选：资源文件
    └── config.json
```

> **注意**：Python 依赖不再使用 `requirements.txt`，而是通过 `SKILL.md` 的 `compatibility` 字段声明。

### SKILL.md 完整示例

```markdown
---
name: weather
description: Query weather information for any location. Use when user asks about weather, temperature, or forecast.
license: MIT
compatibility: Requires Python 3.x with requests library, network access
metadata:
  author: example-org
  version: "1.0"
---

# Weather Skill

查询指定城市的天气信息。

## 输入参数

- `city`: 城市名称 (必需)

## 输出格式

返回 JSON 格式的天气数据。
```

---

## 🔧 关键配置

### 环境变量

```bash
# LLM 配置
BASE_URL=https://api.deepseek.com/v1
API_KEY=your_api_key
MODEL=deepseek-chat

# 沙箱配置
SKILLLITE_SANDBOX_LEVEL=3     # 1/2/3
SKILLLITE_MAX_MEMORY_MB=256   # 内存限制
SKILLLITE_TIMEOUT_SECS=30     # 超时时间
SKILLLITE_AUTO_APPROVE=false  # 自动批准危险操作
SKILLLITE_NO_SANDBOX=false   # 禁用沙箱
```

环境变量 key 定义在 `skilllite-core/config/env_keys.rs`，支持 legacy 兼容。配置来源优先级：CLI/显式参数 > 环境变量 > .env 文件 > 默认值，详见 [ENV_REFERENCE](./ENV_REFERENCE.md#配置来源优先级)。

---

## 🛡️ 安全机制

### 1. 沙箱隔离

**macOS (Seatbelt)**:
- 文件系统隔离：只能访问 Skill 目录和临时目录
- 网络隔离：默认禁用，可按域名白名单开启（通过 network_proxy）
- 进程隔离：每个 Skill 独立进程

**Linux (Namespace + Seccomp)**:
- Mount namespace：隔离文件系统视图
- PID namespace：隔离进程空间
- Network namespace：隔离网络
- Seccomp BPF：限制系统调用（阻止 AF_UNIX socket 创建）
- 支持工具：bubblewrap (bwrap) 或 firejail

**Windows (WSL2 Bridge)**:
- 通过 WSL2 桥接至 Linux 沙箱

### 2. 静态代码扫描

**检测项**:
- 代码注入：`eval()`, `exec()`, `__import__()`
- 进程执行：`subprocess`, `os.system`
- 不安全反序列化：`pickle.loads`, `yaml.unsafe_load`
- 内存炸弹：大数组分配、无限循环
- 系统访问：环境变量、用户信息

### 3. 资源限制

- 内存限制：通过 RSS 监控，超限终止
- 时间限制：超时自动终止
- 进程数限制：防止 fork 炸弹

### 4. 强制拒绝路径 (`sandbox/seatbelt.rs`)

**始终阻止写入的敏感文件**：

| 类别 | 文件示例 |
|------|----------|
| Shell 配置 | `.bashrc`, `.zshrc`, `.profile` |
| Git 配置 | `.gitconfig`, `.git/hooks/*` |
| IDE 配置 | `.vscode/settings.json`, `.idea/*` |
| 包管理器 | `.npmrc`, `.pypirc`, `.cargo/config` |
| 安全文件 | `.ssh/*`, `.gnupg/*`, `.aws/credentials` |
| AI/Agent 配置 | `.mcp.json`, `.claude/*`, `.cursor/*` |

### 5. 供应链安全 (`security/dependency_audit/`)

使用 OSV (Open Source Vulnerabilities) API 扫描 Skill 依赖中的已知漏洞，需要 `audit` feature。

### 6. 其他保护

- **Bash 验证器** (`bash_validator.rs`)：检测危险 bash 命令
- **文件移动保护** (`move_protection.rs`)：防止恶意文件覆盖关键路径
- **用户授权**：Level 3 先做统一预检（`SKILL.md` + 入口脚本）；若预检生成需审阅的报告（含中等脚本告警、SKILL.md 告警或扫描失败提示），CLI 由 runner 在 TTY 上征求同意，Agent/MCP 由宿主侧确认；`SKILLLITE_AUTO_APPROVE` 作用于 CLI 侧同一门控。

### 7. Swarm HTTP API（`skilllite swarm`）

- **默认绑定**：`127.0.0.1:<端口>`（仅本机回环）。需他机连接时使用 `--listen 0.0.0.0:<端口>`。
- **mDNS**：绑定为纯回环时会跳过注册（局域网组网需监听所有接口的地址）。
- **认证**：可选共享密钥 `SKILLLITE_SWARM_TOKEN`。设置后 `GET /status`、`GET /can-do`、`POST /task` 均要求 `Authorization: Bearer <token>`；节点间转发与 `delegate_to_swarm` 在设置了该变量时会自动携带相同头。若监听 `0.0.0.0` 且未设置 token，启动时会打警告日志。

---

## 🔗 依赖关系

### Rust 依赖 (Cargo.toml)

```toml
[dependencies]
# 核心
clap = { version = "4", features = ["derive"] }  # CLI 解析
serde = { version = "1", features = ["derive"] } # 序列化
serde_yaml = "0.9"                               # YAML 解析
serde_json = "1.0"                               # JSON 解析
anyhow = "1.0"                                   # 错误处理
thiserror = "..."                                # 类型化错误
regex = "1.10"                                   # 正则表达式
tempfile = "3.10"                                # 临时文件
sha2 = "..."                                     # SHA 哈希
tracing = "..."                                  # 结构化日志
chrono = "..."                                   # 时间处理
rayon = "..."                                    # 线程池 (stdio_rpc, skilllite-commands scan)
walkdir = "2.5"                                  # 递归目录遍历 (skilllite-commands scan)
zip = "..."                                      # ZIP 解压

# 可选 (feature-gated)
tokio = { ..., optional = true }                 # 异步运行时 (agent)
reqwest = { ..., optional = true }               # HTTP 客户端 (agent)
rusqlite = { ..., optional = true }              # SQLite (executor)
ureq = { ..., optional = true }                  # HTTP (audit)
sqlite-vec = { ..., optional = true }            # 向量搜索 (memory_vector)

# 平台特定
[target.'cfg(target_os = "linux")'.dependencies]
nix = { version = "0.29", features = ["process", "mount", "sched", "signal"] }
libc = "0.2"

[target.'cfg(target_os = "macos")'.dependencies]
nix = { version = "0.29", features = ["process", "signal"] }
```

### Python SDK

零运行时依赖，通过打包的 skilllite 二进制完成所有操作。

---

## 🏛️ 防腐化原则

### 依赖规则

```
入口层(CLI/MCP/stdio_rpc) → Agent → Executor → Sandbox → Core
Core 不依赖上层；Agent 是 Core 的客户，不是 Core 的一部分
```

### 接口优先

- Sandbox 只依赖 `SandboxConfig` struct，不依赖 `SkillMetadata` 具体类型
- 新能力通过「注册」接入，禁止 `if tool_name == "xxx"` 硬编码

### 依赖纪律

| 层级 | 允许 | 禁止 |
|------|------|------|
| Core | serde, anyhow, regex, dirs | tokio, reqwest, rusqlite |
| Sandbox | core, tempfile, nix | tokio, reqwest |
| Executor | core, rusqlite | tokio |
| Agent | 全部 | — |

---

## 📝 重构指南

### 如果需要重构 Rust 沙箱

1. **保持 CLI 接口兼容**：`run`, `exec`, `scan`, `validate`, `info`, `security-scan`, `bash` 命令
2. **保持输出格式**：成功时输出 JSON 到 stdout，错误信息输出到 stderr
3. **安全级别逻辑**：Level 1 无沙箱 / Level 2 仅隔离 / Level 3 隔离+扫描
4. **解耦约定**：通过 `SandboxConfig` 和 `RuntimePaths` 传参，不直接依赖上层模块

### 如果需要添加新工具

1. 在 `skilllite-agent/extensions/` 下创建模块，实现 `tool_definitions()` 和执行逻辑
2. 在 `extensions/registry.rs` 中注册工具
3. 不通过改动 `agent_loop/mod.rs` 主循环硬接工具；编排逻辑保持稳定，新能力走 extensions

### 如果需要支持新平台沙箱

1. 在 `crates/skilllite-sandbox/src/` 下实现平台模块（如 `landlock.rs`）
2. 在 `runner.rs` 中按平台选择后端
3. 通过 feature flag 控制编译

---

## 📌 注意事项

1. **不要修改 `.skills/` 目录**：这是示例 Skills，用户可能有自定义内容
2. **保持向后兼容**：API 变更需要考虑现有用户
3. **安全第一**：任何涉及沙箱的修改都需要仔细审查
4. **跨平台支持**：macOS、Linux、Windows 的沙箱实现不同，需要分别测试
5. **Feature Flag 纪律**：新模块应明确属于哪个 feature，避免不必要的依赖引入

---

*文档版本: 1.4.2*
*最后更新: 2026-04-08*
