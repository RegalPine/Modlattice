# B11 Web／Tauri 工作台与 TaskFlow 前端证据（进行中）

## 范围与当前结论

- 本文件记录 B11 的**三个切片**：
  1. §2「Local 嵌入式宿主接口 + Desktop（Tauri 2）原生装配」（计划 §366／§367） ；
  2. §1 `apps/workbench` 共享工作台（计划 §358–§363）——门禁与浏览器端到端已真实跑通；
  3. §3「TaskFlow 前端模板」（计划 §369–§373／§380–§383）——**本轮新建**，生成工程的
     后端／前端均已真实编译、测试并在浏览器里跑通端到端。
- **B11 整批仍未完成**，不得据本文件宣称 B11 验收：
  - §1 依赖的列表／详情／审批端点在 Local 宿主仍未接线，前端只做如实呈现（见「诚实边界」）；
  - §3 的前端验收靠**外部真实命令**（tsc／vitest／playwright／vite build）取证，
    平台 Worker 受控执行仍只覆盖生成工程的后端 cargo（见下 §3「诚实边界」）；
  - Prototype `manifest.yaml` 仍未被平台 `ManifestParser` 接受，Prototype 装载验收未闭环。
- 计划 §385 的「TaskFlow 有可见项目／任务管理 UI、可访问 API、GT 与标签筛选通过」 已在生成工程上取得真实证据
  （浏览器 5 例端到端 + 13 例 GT 集成 + 标签筛选／逻辑删除），详见下 §3 验证表。
- 计划 §385 的「Web 浏览器完成来源／需求／模型／生成／执行／审批主流程」**仅部分有证据**：
  需求建模（创建 → 按 modelId 回读）已在真实宿主上端到端跑通；来源导入、模型／生成／审批主流程因端点未接线**无证据**。

## 环境

- macOS（darwin 26.7.3），Rust 工具链按 `rust-toolchain.toml`；Node v24.13 / npm 11.6（npm registry = npmmirror）。
- 前端依赖（`apps/workbench/package.json`）：React 18.3.1、TypeScript 5.6.3、Vite 6.0.5、Vitest 3.2.7、
  jsdom 25、@testing-library/react 16.1.0、user-event 14.5.2、@playwright/test 1.49.1。
- 新增依赖经 crates 镜像解析：`tauri 2.13.1`、`tauri-build 2`、`keyring 3.6.3`。
- 生成工程前端（`templates/package.json.j2` 内精确钉版）：React 18.3.1、TypeScript 5.6.3、Vite 6.0.5、
  Vitest 3.2.7、jsdom 25.0.1、@testing-library/react 16.1.0 + user-event 14.5.2 + jest-dom 6.6.3、
  @playwright/test 1.49.1；后端 axum 0.8 + rusqlite 0.31（bundled）+ tokio。
- 取证目录必须位于**任何 cargo workspace 之外**（本轮用仓库根 `.verify-taskflow/`，已 `.gitignore`）：
  否则在 `modlattice/target/` 下跑 `cargo build` 实际会编译外层 workspace，证据无效。
- 工作树为**未提交**状态（基础 HEAD `b92874b`）。

## B11 §2 交付（Local + Desktop）

### Local（`modlattice-local`）

1. `src/host.rs` —— 进程内可启停宿主（ARCH-013 §4.3 / B11 §2）：
   - `LocalHost::start` 与 `serve` 子命令同源：同一 loopback listener 挂载 REST（`/api/v1`）与
     Remote MCP（`/mcp`）合并路由；启动执行 `dispatcher().recover()`（上次遗留 CLAIMED 回队）；
     后台派发循环把 ACCEPTED 推进到 RUNNING；`shutdown` 走 axum graceful shutdown 并 `abort` 派发任务；
     宿主自持 Tokio runtime，随句柄析构释放。
   - 端口传 `Some(0)` 由 OS 分配，真实地址经 `addr()`／`base_url()`／`api_base_url()` 暴露。
2. `src/credential_store.rs` —— OS 安全存储适配（ARCH-011 / B11 §2，`keyring 3`）：
   - `CredentialStore` 端口 + `KeyringStore`（生产，OS keystore）+ `InMemoryStore`（测试／仅内存会话）。
   - 未命中必须返回 `CredentialError::NotFound`，**不以空串冒充成功**；5 个单测覆盖往返、覆盖写、
     未命中、删除幂等、同 service 内 account 隔离。
3. `tests/host_http_flow.rs` —— 嵌入式宿主端到端：进程内 `start` → 真实 HTTP 请求（reqwest blocking）→
   断言路由已服务（2xx 或按 B01 fail-closed 的 503，**非 404、非连接失败**）→ `shutdown` 后端口不再接受连接。
4. `Cargo.toml`：`keyring = "3"`；`tokio` 增加 `rt-multi-thread`。

### Desktop（`modlattice-desktop`）

1. `Cargo.toml`：`tauri`／`tauri-build`／`tokio`／`modlattice-local` **全部 optional**，由 `desktop` feature 门控；
   `[[bin]] required-features = ["desktop"]` → `cargo build/test --workspace`（默认 feature）**不拉取 Tauri 依赖树**
   （计划 §8）。注意：`scripts/check.sh` 的 clippy 步骤使用 `--all-features`，**会**实际编译 Tauri 树，
   因此门禁已覆盖 Tauri 侧编译与 lint 正确性（见下验证表）。
2. `build.rs`：仅 `#[cfg(feature = "desktop")]` 时执行 `tauri_build::build()`，否则只登记 `rerun-if-changed`。
3. `tauri.conf.json`：主窗口 `main`（1280×800，最小 960×600）、CSP（`connect-src` 仅放行 self 与 loopback）、
   `frontendDist` 指向 `../../apps/workbench/dist`、`bundle.icon` 指向 `icons/icon.png`。
4. `capabilities/default.json`：仅 `core:default`；**不授予**任意 shell／文件／网络能力。
5. `src/main.rs`：`required-features` 门控的原生入口。
6. `src/host.rs`：`DesktopHost`（本地宿主句柄 + 远端目标）、`HostStatus`、
   `ConnectionTarget::{Local, Remote}`、`shutdown_if_running`（无宿主时幂等成功，供退出钩子）、
   `validate_remote_base_url`（仅接受 `http`/`https` 且必须带非空 host；非法值不覆盖既有目标）。
7. `src/commands.rs`：9 个受限 command——`start_local_host`／`shutdown_local_host`／`host_status`／
   `set_remote_server`／`clear_remote_server`／`connection_target`／`store_token`／`get_token`／`delete_token`。
   启动与停止经 `tauri::async_runtime::spawn_blocking` 执行（装配含 SQLite 打开与端口绑定），**不冻结 WebView 主线程**。
   业务调用一律由前端 REST 客户端发出，原生侧不复制业务逻辑、不直接持有业务数据库。
8. `src/lib.rs::run()`：`manage(Arc<DesktopHost>)`、注册 9 个 command，并在 `tauri::RunEvent::Exit`
   时 `shutdown_if_running()`（**回收失败打印告警，不静默**）——对应计划 §377「退出时关闭 listener、
   停止受理和回收任务」。
9. `icons/icon.png`：由 `scripts/gen-icon.py`（纯标准库，无网络依赖）生成的 32×32 占位图标，
   使 `generate_context!` 的资源内嵌可编译；真实品牌图标待替换。

## B11 §2 验证（真实命令与结果）

| 命令 | 结果 |
|---|---|
| `cargo build --workspace --all-targets`（默认 feature） | 通过；desktop 二进制因 `required-features` 跳过，未编译 Tauri |
| `cargo clippy -p modlattice-desktop -p modlattice-local --all-targets -- -D warnings` | 通过 |
| `cargo test -p modlattice-local` | 23 单测 + `tests/host_http_flow.rs` 集成，全部通过 |
| `cargo check -p modlattice-desktop --features desktop` | **EXIT=0**：Tauri 依赖树、`tauri-macros` 的 `generate_handler!`（9 个 command 签名）、`generate_context!` 资源内嵌全部通过 |
| `cargo clippy -p modlattice-desktop --features desktop --all-targets -- -D warnings` | **EXIT=0** |
| `cargo test -p modlattice-desktop --features desktop` | **33 passed**（含 4 个 host 目标／回收单测） |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings`（即 `check.sh` 步骤 2） | **EXIT=0**：开启 `desktop` 的全 workspace lint 全绿 |
| `bash scripts/check.sh` | **6/6 通过**（fixtures / xref / fmt / clippy / test / check / doc / deps），`CHECK_EXIT=0` |
| `bash scripts/check.sh`（`MODLATTICE_GATE_DESKTOP=0`） | **CHECK_EXIT=0**：核心门禁不拉 Tauri 树，desktop feature 显式报 BLOCKED |
| `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` | **38 tests OK**（含新增 9 例 desktop 门禁探测） |
| `python3 scripts/deps-check.py` | 22 个成员 crate 全部通过；desktop 声明边含 `tauri`/`tauri-build`/`tokio`（HOST 层不禁） |

## B11 §1 `apps/workbench` 共享工作台

### 交付

- 工程：`package.json`／`package-lock.json`／`tsconfig.json`／`vite.config.ts`／`vitest.config.ts`／
  `playwright.config.ts`／`index.html`／`src/styles/tokens.css`。
- 契约层：`src/api/client.ts`（统一 REST 客户端：成功 `{data}`／列表 `PaginatedResponse`／错误 `ErrorResponse`
  → `ApiError`；幂等键与执行身份头）、`src/api/contracts.ts`、`src/api/ids.ts`
  （`newEntityId` + `isCanonicalEntityId`：服务端只接受小写连字符 UUID）。
- 会话：`src/auth/SessionProvider.tsx`——令牌只在内存（Desktop 走 keyring 的 `store_token`/`get_token`/`delete_token`），
  连接后经 `GET /api/v1/auth/verify` 回读可信身份；导出 `isDesktopHost`／`invokeDesktop` 桥接 9 个 Tauri command。
- 组件：`Navigation`（与 Rust `navigation.rs` 同构的 10 项一级导航，hash 路由）、`PageState`（10 态，带 `data-state`）、
  `ExecutionStatus`、`ExecutionPoller`（非终态轮询 + 取消）。
- 页面：Connect + 九类业务页（Overview／Assets 列表／AssetDetail／ModelEditor／Review／Execution／Monitor／
  Comparison／Settings）。未接线端点一律如实显示 `failed`（含「端点未接线（503 CODE）」）或 `read_only`，
  **不以空列表或伪成功冒充**。
- 测试：`src/**/*.test.ts(x)` 共 9 个文件 49 例 + `tests/workbench.spec.ts` 4 例浏览器端到端。

### §1 当轮发现并修复的两处服务端缺陷（由 e2e 暴露）

1. **CORS 默认不放行任何来源 → 浏览器端 `TypeError: Failed to fetch`**。
   `modlattice-rest` 原 `CorsLayer::new()` 不产生 `access-control-allow-origin`，Web 工作台（5173）直连
   本地宿主（3847）必然被浏览器拦截。修复：新增
   `routes::build_router_with_state_and_origins(state, allowed_origins)`（**空白名单＝不放行**，非空时按条目
   精确放行，仅允许契约方法与请求头、不启用凭据）；`modlattice-local` 新增 `src/cors.rs`
   （环境变量 `MODLATTICE_CORS_ALLOWED_ORIGINS`，逗号分隔），`serve` 与 `LocalHost::start` 同源接线。
   既有「默认路由不得出现 `access-control-allow-origin`」断言仍通过。
2. **数字型分页查询参数必然 400**：`serde_urlencoded` 把数值类型转发为字符串，`PaginationParams` 的
   `Option<u32>` 直接派生在 `?page=1` 时返回 `400 invalid type: string "1", expected u32`。
   修复：`pagination.rs` 新增 `deserialize_opt_u32`（同时接受整数与字符串、空白视为未提供、非法值报错）。

### 验证（真实命令与结果）

| 命令 | 结果 |
|---|---|
| `npx tsc --noEmit` | **EXIT=0** |
| `npx vitest run` | **9 files / 49 passed** |
| `npm run build`（vite build） | **EXIT=0**（`dist/index.html` + `assets/`） |
| `cargo clippy -p modlattice-rest -p modlattice-local --all-targets -- -D warnings` | **EXIT=0** |
| `cargo test -p modlattice-rest -p modlattice-local` | 全绿（rest 23 单测 + 4 集成；local 单测与 3 个集成套件） |
| `bash scripts/check.sh`（本轮 Rust 改动后复跑） | **CHECK_EXIT=0**：6/6（fixtures / xref / fmt / clippy / test / check / doc / deps），desktop feature 已执行 |
| `MODLATTICE_E2E_BASE_URL=http://127.0.0.1:3847 npx playwright test` | **4 passed**（真实 Local 宿主，无跳过） |

e2e 覆盖：未连接只显示连接页 → 签发会话 → 总览 + 主导航 + 设置页回读服务端主体；
创建需求模型 → `output.modelId` → 按 modelId 真实回读落库资产；未接线列表端点如实 `failed`；
需求域无列表端点时只给按 modelId 回读入口（`read_only`）。

### 诚实边界

1. e2e 需宿主显式放行来源：`MODLATTICE_CORS_ALLOWED_ORIGINS=http://127.0.0.1:5173`；默认仍不放行任何跨域。
2. Local 宿主仍未接线：`GET /executions`、`GET /executions/{id}/logs`、projects/models/schemas/prototypes/generations
   的列表与详情、approvals——前端只如实呈现，**未接线即未验收**。
3. 查询参数被拒时（非法 `page`）宿主仍返回**纯文本 400**，未走统一 `ErrorResponse`——REST 契约待收口项。
4. Desktop（Tauri）原生窗口仍未启动运行（见下「环境阻塞与诚实边界」第 1 条）；`invokeDesktop` 桥接仅经类型与单测覆盖。

## B11 §3 TaskFlow 前端模板（本轮新增）

### 交付

- 模板总数 **26**（后端 10 + 前端 16），全部经 `phase4_generation::TEMPLATES` 走正式生成入口落盘：
  - 后端补齐 `src/lib.rs.j2`（axum 路由 + handler，使生成工程为 **lib + bin 双目标**，集成测试可直接复用路由）；
  - 前端配置 5 件：`index.html.j2`、`tsconfig.json.j2`（strict + `noUncheckedIndexedAccess`）、
    `vite.config.ts.j2`（`/api` 同源代理 → 后端不再需要 `CorsLayer::permissive()`）、
    `vitest.config.ts.j2`（jsdom）、`playwright.config.ts.j2`（`webServer` 同时拉起后端与前端，
    `channel: 'chromium'`）；
  - 前端源码 7 件：`main.tsx`／`App.tsx`（加载、就绪、失败三态 + 重试）／`api.ts`（含 `ApiError`、
    表单校验、标签规范化）／`ProjectList.tsx`／`TaskList.tsx`（状态流转、标签筛选）／`TaskForm.tsx`／`styles.css`；
  - 前端测试 3 件：`tests/api.test.ts.j2`（REST 失败态 5 例）、`tests/task_form.test.tsx.j2`（表单与规范化 5 例）、
    `tests/taskflow.spec.ts.j2`（浏览器端到端 5 例）。
- 已确认业务规则在 UI 上可见：负责人、优先级、截止日期（仅校形态）、标签（去 `#`／去重／排序 + `?tag=` 筛选）、
  任务逻辑删除、重开清除完成时间、含有效任务的项目不可删（409 并显示服务端原因）。
- 资产声明与渲染器同源：`mapping.yaml` MAP-001~MAP-026（含 26 项 `templateRefs`）、
  `manifest.yaml` 26 项 `assets.templates`、`project_structure.yaml` 26 个 GENERATED 路径。
- 资产漂移门禁（`phase3_prototype.rs`，共 4 条）：`mapping.yaml` 必须由平台 `MappingParser::parse_yaml`
  解析成 `PrototypeMapping`；声明的 `(templateRef, targetPattern)` 集合与渲染器清单严格相等；
  `templateRefs` 指向的 `.j2` 必须存在且数量一致；manifest 资产集与 structure GENERATED 集分别等于渲染器集。
  阶段报告的 `mapping_rules_count` 改为解析所得（原先硬编码为 8）。
- 渲染侧 fail-closed：模板注册失败收集原因并 `Err`，不再静默 `continue`（否则产物静默缺文件）；
  新增 `crate_name` 上下文（`taskflow-generated` → `taskflow_generated`）；
  `phase4_renders_every_template_without_placeholders` 断言文件数 == 模板数、字节非空、磁盘可读、无残留 `{{`／`%}`。
- 取证入口（2 个 bin）：`taskflow-render`（渲染并打印 path/size/sha256）、`taskflow-verify`
  （对已渲染工程调 phase5 受控 Worker 真跑 Build/Test）。

### 本轮发现并修复的真实缺陷（均由真实执行暴露，非阅读发现）

1. **生成工程编译失败**：`lib.rs.j2` 三个 helper 返回类型写成 `-> Err` → `error[E0573]: expected type, found variant Err`。修为 `-> ApiError`。
2. **GT-006b 真实失败**（`left: ["#urgent","ui","urgent"]  right: ["ui","urgent"]`）：`db.rs.j2` 的 `update_task`
   直接用请求原值写 `task_tags`，绕过 `normalize_tags`。改为写规范化后的 `next.tags`，并补回归单测
   `update_task_persists_normalized_tags`。
3. **生成工程编译告警** `unused imports: delete and patch` → `routing::{get, post}`。
4. **Playwright 3 failed / 2 passed**：① `getByText(项目名)` strict-mode violation（同时命中 `<li>` 与 `<h2>`）；
   ② `getByRole('button', {name: '删除'})` 默认**子串**匹配命中侧栏「删除项目 X」，导致用例误删项目。
   修复：组件补 `project-row-<id>`／`delete-project`／`delete-task` 测试标识，spec 改用 `exact: true` + 行内作用域定位。
5. **manifest 资产漏项**：`templates/src/domain/mod.rs.j2` 未登记 → 新增的漂移门禁首跑即报红并补齐。
6. **`mapping.yaml` 不符合平台契约**：多余的 `transformation` 块、`targetType` 非 SCREAMING_SNAKE_CASE、
   `input` 变体字段命名错误（`modelType` 应为 `model_type`）——由 `MappingParser` 连续报错驱动逐项修正。
7. **生成工程 clippy 未过 `-D warnings`**：`Task::new` 8 参触发 `clippy::too_many_arguments`（阈值 7）→
   沿用仓储侧 `create_task` 已有的显式 `#[allow]` 并写明理由（参数与落库列一一对应，拆结构体只是绕过 lint）。

### 验证（真实命令与结果，全新目录一次渲染到底）

| 命令 | 结果 |
|---|---|
| `cargo run -p taskflow --bin taskflow-render -- ../.verify-taskflow/gen6` | **26 个产物落盘**（逐个 path/size/sha256），RENDER_EXIT=0 |
| 生成工程 `cargo test` | **18 单测 + 13 GT 集成全绿**，无编译告警，CARGO_TEST_EXIT=0 |
| 生成工程 `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT=0** |
| `cargo run -p taskflow --bin taskflow-verify -- <gen6>` | **VERIFIED**：phase5 受控 Worker 真实退出码 toolchain-probe 0／`cargo build --offline` 0／`cargo test --offline` 0，test stdout 摘要 `6aebb6fcfda82e31…` |
| `npm install` | **added 194 packages**，NPM_EXIT=0 |
| `npm run typecheck`（tsc 5.6.3 `--noEmit`） | **TS_EXIT=0** |
| `npm test`（vitest 3.2.7） | 2 files／**10 passed**，VITEST_EXIT=0 |
| 变异检查（防空断言） | 将两条断言故意改错 → vitest 报 **2 failed**；随后按 sha256 `17df38da…` 还原字节并重跑全绿 |
| `npx playwright test`（真实 Chromium） | **5 passed (14.4s)**，PW_EXIT=0 |
| `npm run build`（vite build） | **BUILD_EXIT=0**（31 modules → `dist/`） |
| `cargo test -p taskflow` | 57 lib + 113 集成（10 个套件）全绿，TEST_EXIT=0 |
| `cargo clippy -p taskflow --all-targets -- -D warnings` | **EXIT=0** |
| `bash scripts/check.sh` | **CHECK_EXIT=0**：6/6（fixtures / xref / fmt / clippy / test / check / doc / deps），155 行 `test result: ok` 无失败 |
| `python3 scripts/deps-check.py` | 通过（未引入 `serde_yaml`：改用平台 `MappingParser` + 行扫描做资产门禁） |

### 诚实边界

1. 前端验收（tsc／vitest／playwright／vite build）是**外部真实命令**，未接入平台 Worker 受控执行与 GT 事件链；
   `taskflow-verify` 的 VERIFIED 只覆盖生成工程后端 cargo。
2. **复用旧输出目录重渲染会被拦下**：`WriteGrant::generated(None)` 不带 `trusted_digest`，内容变化的 Generated
   文件触发 `旧摘要与磁盘现状不符，疑似被外部编辑，保留现场`（字节未变的文件走 Unchanged 不受影响）。
   这是 fail-closed 的正确行为，但也说明「就地增量更新生成工程」尚未接线，本轮取证均用全新目录。
3. `taskflow-verify` 传相对目录会被策略拒（`work_root` 未规范化就拼 cwd）——驱动内 `canonicalize()` 绕过，
   平台侧 `LocalWorker` 对相对根的处理仍是待收口项。
4. `manifest.yaml` **未被平台 `ManifestParser` 接受**（一次性探针真实报错：
   `prototype: unknown field 'architectureType', expected one of id,name,version,description,category at line 11`），
   因此 manifest 门禁只是行扫描级对齐，完整 Prototype 装载验收未做。
5. GT 门禁 `tests/functional_tests_gt.rs`（13 例）仍是对渲染产物 `tests/functional.rs` 的 needle 字符串检查，
   不是平台执行器判定；生成工程的真实 HTTP 集成测试由 `cargo test` 跑（见上表）。
6. 浏览器端到端依赖本机 Chromium 与可用端口；CI 三平台未执行。

## 环境阻塞与诚实边界

1. **Tauri 原生窗口未启动运行**：`--features desktop` 的 check／clippy／单测只证明 Rust 侧类型、宏与资源内嵌正确，
   **不等于**「Tauri 真创建窗口、连接本地／远端、执行真实操作并退出」。计划 §383／§385 要求 Desktop 专属 CI
   **实际构建／启动**，本机无图形自动化手段，macOS／Windows／Linux 三平台启动验收均**未执行** → **BLOCKED（环境）**。
2. `apps/workbench/dist/` 为 `vite build` 真实产物（`index.html` + `assets/`，已 `.gitignore`），
   供 Tauri `frontendDist` 使用；它是构建输出而非交付源，验收以 `src/` 与门禁命令为准。
3. `crates/modlattice-desktop/gen/` 为 `tauri-build` 生成物，已 `.gitignore`。
4. **远端 Server 连接未端到端验证**：本轮仅在原生侧登记／校验远端 base_url 并把用户 Token 交 OS keystore；
   真实远端登录与业务调用链路依赖 Server 部署与前端 REST 客户端（均未完成）。
5. 凭据生产后端 `KeyringStore` 的单测未覆盖（依赖 OS keystore 交互）；本轮只对 `InMemoryStore` 做端口语义单测。
6. **门禁副作用已处置**：`scripts/check.sh` 步骤 2 原使用
   `cargo clippy --workspace --all-targets --all-features`，而 `desktop` feature 现在会拉起 Tauri 依赖树；
   `.github/workflows/ci.yml` 三平台矩阵中 `ubuntu-latest` **不预装** `libwebkit2gtk-4.1-dev`，
   `--all-features` 在 Linux 上会因缺系统依赖而失败，与计划 §383 冲突。已按计划 §383 改为**环境门控**：
   - 新增 `scripts/desktop-gate.py`（+ `scripts/tests/test_desktop_gate.py` 共 9 例）：探测当前环境能否真实编译
     `modlattice-desktop --features desktop`；`MODLATTICE_GATE_DESKTOP=1|0` 可强制开／关；不调用 shell；
     缺依赖一律 `BLOCKED` 并给出原因，绝不因跳过而伪报通过。
   - `check.sh` 核心 lint 改为 `--workspace --exclude modlattice-desktop --all-targets --all-features`
     （其余 crate 的 feature 覆盖不变）+ `cargo clippy -p modlattice-desktop --all-targets`（默认部分始终检查）；
     desktop feature 的 clippy 与单测仅在 `EXECUTED` 时执行，否则显式打印 BLOCKED；
     探测结果落盘 `target/gate/desktop-gate.json`；结尾结论行区分两种状态。
   - 实测：`MODLATTICE_GATE_DESKTOP=0` 与本机默认（EXECUTED）两条路径均 `CHECK_EXIT=0`。
   - **仍需注意**：BLOCKED 分支只保证核心门禁可运行，**不代表** Linux/Windows 上的 Tauri 编译已验证；
     三平台实际构建／启动属 Desktop 专属 CI 范围，仍未执行。

## 后续

- **Prototype manifest 与 MLT-08-02 契约对齐**：让 `manifest.yaml` 能被平台 `ManifestParser` 装载并纳入门禁。
- **生成工程前端的受控执行**：把 tsc／vitest／playwright 纳入 phase5 Worker 证据链（含 GT 事件）。
- **就地增量更新**：`WriteGrant` 需携带磁盘旧摘要（journal → trusted_digest），否则重渲染只能写全新目录。
- **REST 契约待收口**：查询参数拒绝路径统一为 `ErrorResponse`；列表／详情／审批端点接线。
- **Desktop 专属 CI**：三平台原生构建／启动，需图形环境，属外部阻塞。
