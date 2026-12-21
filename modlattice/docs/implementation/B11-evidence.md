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
  - Prototype `manifest.yaml` **已重写为 MLT-08-02 标准形状**，被平台 `ManifestParser` + `ManifestValidator`
    真实接受并纳入门禁（见「B11 §3 追加收口」）；`PrototypeLoader::load` 已按 MLT-ARCH-008 §8.2
    **九阶段重写**并接进 phase3，人类可读 ID 改为平台确定性派生（见下「B11 §3 再追加收口」）。
    本地 prototype 包的装载验收**已闭环**；Registry（仓库／REST）侧的包检索与获取**已由 §十一 A7 接线**
    （见文末「A7 收口」节；取包装载与权威发布的现场取证同步记在 `B12-evidence.md` 的 A7 追加节）。
    A7 之后仍开的口子只有写侧治理端点与包正文受控内容接口，见该节「A7 残余边界」。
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
2. ~~**复用旧输出目录重渲染会被拦下**~~ → **已闭合**（见下「B11 §3 追加收口」）：`trusted_digest` 已接线，
   同目录原地重写 26 个产物通过且摘要集合与首轮一致。仍存的边界：摘要来源是**调用方持有的上一轮生成记录**
   （bin 落 `<输出目录>/.render-record.json`），未接平台 GP-E13 Journal 存储；且这是**原地全量重写**，
   不是 MLT-09 的增量差异生成（故 `generation.capabilities` 也**不声明** `incremental-generation`）。
3. `taskflow-verify` 传相对目录会被策略拒（`work_root` 未规范化就拼 cwd）——驱动内 `canonicalize()` 绕过，
   平台侧 `LocalWorker` 对相对根的处理仍是待收口项。
4. ~~`manifest.yaml` **未被平台 `ManifestParser` 接受**~~ → **已闭合**：重写为标准形状后
   `ManifestParser::parse_yaml` + `ManifestValidator::validate` 均通过，phase3 报告字段全部来自解析结果
   （旧形状的真实报错 `prototype: unknown field 'architectureType'` 已由标准字段 + §13 扩展命名空间承接）。
5. GT 门禁 `tests/functional_tests_gt.rs`（13 例）仍是对渲染产物 `tests/functional.rs` 的 needle 字符串检查，
   不是平台执行器判定；生成工程的真实 HTTP 集成测试由 `cargo test` 跑（见上表）。
6. 浏览器端到端依赖本机 Chromium 与可用端口；CI 三平台未执行。

## B11 §3 追加收口：Manifest 契约对齐 + 就地再生成 `trusted_digest`

### 交付

1. **`prototype/manifest.yaml` 重写为 MLT-08-02 标准形状**（旧 179 行自造字段 → 新 110 行）：
   - 只保留平台 `PrototypeManifest` 认得的 11 个顶层键（`deny_unknown_fields` + `camelCase`）；
   - 取值全换成平台词表：`category: full-stack-application`（旧 `FULL_STACK_WEB` 是自造词）、
     `lifecycle.status: validated`（旧 `ACTIVE`）、`publisher` 只留 `id`/`name`、`metadata` 只留 `tags`/`license`；
   - **`assets.templates` 改为目录入口**（`templates`）：平台侧 `assets.*` 是 `Option<String>` 路径，
     不是逐文件清单（MLT-08-02 §9.1）；旧版 26 条 `{path,type,description}` 列表连带计数一起移进
     §13 扩展命名空间 `extensions.com.modlattice.taskflow`（`architectureType`/`maturityLevel`/`scope`/
     `capabilities`/`toolchain[5]`/`assetIntegrity.templateCount`/`verification`）。
2. **phase3 装载链从“行扫描对齐”升级为“平台解析”**（`execute()` 7 步）：`MappingParser` → `ManifestParser` →
   `ManifestValidator`（§3.3 字段约束 / §9.3 路径穿越 / §8.7 依赖环）→ §9.5 资产入口存在性 →
   §10.2 能力词表 + §13 扩展词表（平台枚举 `ArchitectureType::ALL` 等）→ `check_compatibility` 真算
   （`UNKNOWN` 不美化成 `COMPATIBLE`）→ 磁盘 `.j2` 计数；报告里每个数字都有解析来源。
3. **`trusted_digest` 接线**（核心侧，additive）：新增
   `GenerationEngine::execute_with_digests(plan, engine, context, output, trusted_digests)`，按
   `target_path` 命中时构造 `WriteGrant { trusted_digest: Some(..), ..grant }`；`execute()` 委派空表，
   13 处现有 `GenerationOutput` 构造点**零改动**。示例侧新增 `phase4_generation::regenerate()` +
   `previous_digests()`（从上一轮 GP-E13 `files` 抽 `path → content_hash`，重复路径直接报误）。
4. **取证驱动**：`taskflow-render` 新增 `--reuse`，每次成功渲染把整个 `Phase4Result` 落
   `<输出目录>/.render-record.json`，`--reuse` 回读它做原地再生成（记录落在生成目录**外**，不污染产物树）。

### 关键设计：旧摘要绝不能取自磁盘

`ArtifactWriter::authorize_update` 的 Generated 分支比较的是 `grant.trusted_digest` 与
`ContentDigest::of_bytes(当前磁盘字节)`。若为了“跑通”而把当前磁盘字节当作旧摘要回填，
比较永远相等，**外部编辑检测直接失效**。因此摘要只能来自上一轮生成记录（未来应换成 GP-E13 Journal），
本轮因此额外交付了一个**反向负例**：用户改过产物后 `--reuse` 必须失败且保留现场。

### 验证（真实命令与结果）

| 命令 | 结果 |
|---|---|
| `cargo run -p taskflow --bin taskflow-render -- ../.verify-taskflow/gen9` | **26 个产物**落盘 + `.render-record.json`，EXIT=0 |
| 同目录 `taskflow-render ../.verify-taskflow/gen9 --reuse` | **原地重写 26 个产物成功**，EXIT=0；`digest_map` 与首轮**完全相等** |
| 向 `generated-taskflow/README.md` 追加一行后 `--reuse` | **BIN_EXIT=1**：`ArtifactWriter: 旧摘要与磁盘现状不符，疑似被外部编辑，保留现场`；用户字节 `sha256 45ba1a59…` 保留（`cmp` 通过），记录未被覆写 |
| 撤销该编辑后 `--reuse` | EXIT=0（sha 回到 `0f9c81e2…`，即记录中的产物摘要） |
| 新目录 `gen9b` 重渲染 + `--reuse` | 与 `gen9` 记录 `digest_map` 相等 → 跳目录/跳进程字节稳定 |
| 生成工程 `cargo test --all-targets` | **18 单测 + 13 GT 集成全绿**，CARGO_TEST_EXIT=0 |
| 生成工程 `cargo clippy --all-targets -- -D warnings` | **CLIPPY_EXIT=0** |
| `npm install`／`npm run typecheck`／`npm test` | **added 194 packages**／**TS_EXIT=0**／2 files **10 passed**，VITEST_EXIT=0 |
| `npx playwright test`（真实 Chromium） | **5 passed (14.5s)**，PW_EXIT=0 |
| `npm run build`（vite build） | **BUILD_EXIT=0**（31 modules → `dist/`） |
| `cargo run -p taskflow --bin taskflow-verify -- <gen9/generated-taskflow>` | **VERIFIED**，VERIFY_EXIT=0（toolchain-probe／build／test 均退出码 0） |
| `cargo test -p modlattice-generation` | 63 lib（含新增 `regeneration_requires_trusted_digest_and_preserves_external_edits`）+ 5 套件全绿 |
| `cargo test -p taskflow` | 65 lib（含 phase3 13 例、phase4 8 例）+ 10 集成套件全绿 |
| `cargo clippy -p taskflow -p modlattice-generation --all-targets -- -D warnings` | **EXIT=0** |
| `python3 scripts/deps-check.py` | **DEPS_EXIT=0**（未引入 `serde_yaml`） |
| `cargo fmt --all --check` | **FMT_EXIT=0** |
| `bash scripts/check.sh` | **CHECK_EXIT=0**：6/6（fixtures / xref / fmt / clippy / test / check / doc / deps），155 行 `test result: ok` 无失败；desktop feature 本机 **EXECUTED** |
| 门禁附带 `scripts/evidence.py --f CI` | 重写 `CI-evidence.md`：全 workspace **2059 passed / 0 failed**（`taskflow` 170→**178**、`modlattice-generation` 84→**85**），末轮 `execution_id=EXEC-8e0661a-59572-071313`（`check.sh` 每轮重写 `CI-evidence.md` 并刷新该 id，以文件内最新值为准） |

### 变异检查（防空断言）

同时注入 3 处真实偏差：`maturityLevel: FULL_STACK_WEB`、`package.json.j2` 的 typescript 5.6.3 → 5.9.2、
新增未登记的 `templates/frontend/__unregistered.j2` → phase3 套件 **5 failed**：词表越界、
工具链版本漂移、模板目录双向漂移、以及两个走 `execute()` 的用例 fail-closed。另单独注入伪造能力
`generation.capabilities: - "ai-code-autofix"` → **3 failed**，错文即新门禁的原文
`generation.capabilities 含 MLT-08-02 §10.2 词外取值 'ai-code-autofix'`，证明词表门禁真在 `execute()` 里执行。
全部还原后 13 passed。
另：本轮前几跑 `check.sh` 先卡在 fmt，再卡在 `clippy::vec_init_then_push` 与 `clippy::err_expect`
（-D warnings 真门禁生效），逐项修正后转绿；修正后重新渲染并比对，产物字节集合不变。

### 上一轮发现的平台侧 / 规范冲突（→ 三项均已在「B11 §3 再追加收口」闭合）

1. ~~**`PrototypeLoader::load` 装载不了人类可读 ID**：第 10 步调 `PrototypeId::parse`，而 kernel
   `define_identity!` 的 `parse` 走 `EntityId::parse`（**只接受 UUID**）。这与 MLT-08-02 §4.1 建议的
   反向域名／人类可读 ID 直接冲突 → 本轮只用 `ManifestParser` + `ManifestValidator`，**未接** `PrototypeLoader`。~~
   → **已闭合**：装载器改为「UUID 直解，否则按 ADR-017 canonical 口径确定性派生实体 ID」，
   phase3 已真实接上 `PrototypeLoader::load`。修法见下文「再追加收口」§交付 1。
2. ~~**`ManifestTechnology` 容量没有覆盖 §6.3**：只有单一 `language`/`runtime`/`build` 槽位，无法表达
   MLT-08-02 §6.3 要求的多语言工具链与 Role/Optionality。TaskFlow（Rust + TypeScript）只能用
   `language: Rust` + `runtime: Node.js` + `frameworks[]` 近似，真实形状被迫放进 §13 扩展 `toolchain[]`。~~
   → **已闭合**：新增标准字段 `technology.toolchain[]`（§6.3 五要素齐备），扩展命名空间里的那份已删除。
3. ~~**平台不校验 `generation.capabilities` 词表**（字符串透传）→ §10.2 词表门禁只能在调用侧（本例 phase3）执行。~~
   → **已闭合**：`GenerationCapability` 词表 + `ManifestValidator::validate_generation` 落到平台侧，
   调用侧重复的词表常量已删（历史上是双轨）。

## B11 §3 再追加收口：PrototypeLoader 九阶段接线与 Manifest 技术契约对齐

本轮把上一节遗留的三项平台侧冲突全部修完，并把 phase3 从「只跑 `ManifestParser` + `ManifestValidator`」
升级为真正走平台装载器。修复过程中又发现四项同源缺陷（装饰性步骤 / 虚构规范引用 / 引错规范的词表 /
写死的 `passed: true`），一并闭合。

### 交付（平台侧）

1. **`PrototypeLoader::load` 重写为 MLT-ARCH-008 §8.2 的九阶段**（`crates/modlattice-prototype/src/services/mod.rs`）：
   - 原实现的注释写「10 步装载流程，MLT-08-01 §10」——**该引用是虚构的**：正式规范里装载流程是 **9 个阶段**，
     且属 MLT-ARCH-008 而非 MLT-08-01。已按原文对齐：Resolve Prototype Version → Retrieve Prototype Package →
     Verify Package Hash → Parse Manifest → Validate Manifest Schema → Resolve Dependencies →
     Check Runtime Compatibility → Load Mapping Definitions → Create Prototype Context。
   - 签名 `load(manifest, asset_root, expected_package_hash: Option<&str>) -> DomainResult<PrototypeContext>`；
     阶段 3 真实计算包摘要（`ContentDigest::of_canonical`，64 位十六进制）并与期望值比对，不符即
     `IncompatibleAsset` 失败——**不传期望值时仍记录摘要**，供上层做 GP-E13 比对。
   - **`LoadStep` 删掉恒真的 `success: bool`**（旧实现每步无条件写 `true`，是纯装饰），改为
     `{step, stage: &'static str, detail}`，`detail` 携带该阶段的真实产物（版本号／摘要／命中资产数／派生 ID）。
   - 阶段 9 的 `category` **不再静默回落**：`prototype_category()` 为 `None` 直接报错并引 §5.2 受控分类词表。
   - 人类可读 ID：`derive_id` 先试 `PrototypeId::parse`（含 `urn:uuid:` 前缀），解不出则用
     `EntityId::from_content(PROTOTYPE_ID_NAMESPACE, canonical::serialize({"prototypeId": text}))` 确定性派生
     （ADR-017 §Decision 6，v5 风格 UUID），新增命名空间常量 `PROTOTYPE_ID_NAMESPACE = "modlattice:prototype:id:v1"`。
     同一 manifest 两次装载得到**同一** UUID（测试守住）。注：§4.1 只是「**建议**」反向域名形式（非 MUST），
     因此 taskflow 保留可读短名 `taskflow-react-rust-sqlite`，不再为此改 8 处跨文件 ID。
   - `PrototypeContext` 补 `prototype_version` / `package_hash` / `resolved_assets`（ARCH-008 §8.3 建议字段）。
2. **`ManifestValidator` 补齐平台侧词表与约束校验**（`manifest/mod.rs`，注册为 `validate()` 第 9 步）：
   新增 `validate_generation`（`generation.entrypoint` 为空 → Error 引 §10.1；能力 ∉
   `GenerationCapability::parse` → Error 引 §10.2；重复声明 → Warning）、`check_technology_item`
   （§6.3 五要素 + role 必须落 §6.2 词表）、`check_version_constraint`（§6.4），并在
   `validate_dependencies` 内补 §8.1 类型词表与 §8.2 版本约束校验。错误文本带**完整词表**，便于调用方直接改正。
3. **`VersionConstraint::parse` 落地 §6.4 五种约束并拒绝自由文本**（`assets/mod.rs`）：旧实现把
   一切输入静默包成 `Exact`（§6.4 末段明令「不允许使用含义不明确的自由文本作为唯一版本约束」）。
   现只认五种写法：`1.82`/`==1.82`→`Exact`、`>=1.82`→`Min`、`<=1.82`→`Max`、
   `1.0.0..=2.0.0`→`Range`、`!1.2.3`→`Excluded`；其余一律报错而不降级——含 strict 的 `>` / `<`
   （与含端点的 Min/Max 语义不同）以及 `^` / `~` / `*`。`checked_version` 收紧为
   「首个 `-`/`+` 之前的核心号段逐段纯数字」（允许可选 `v` 前缀），因此 `3.x`／`1.82.x`／
   `latest`／空串全部被拒。`to_text()` 与 `parse` 往返一致。
4. **`DependencyType` 对齐 §8.1（修复错误引用）**：旧枚举带注释自称「MLT-08-02 §8.1，5 种」，
   取值却是包管理器口径的 `Required/Optional/Development/Runtime/Build`——**是代码把规范引错了**。
   读原文确认 §8.1 的 5 类为 Prototype / Asset / Technology / External Tool / Generator Capability，
   已改为规范口径并补 `ALL/as_str/parse`（`parse("External Tool")` 可用）。该类型此前仅被转换器与
   自身测试引用，无存储／生成侧使用，替换无外溢。
5. **`PrototypeValidator` 八层全部接真判据**：compatibility／dependency／lifecycle 三层原先无条件
   `passed: true`。现 identity 层加 `!prototype_id().is_nil()`、version 层用 `prototype_version().is_ok()`、
   technology 层用 `to_technology_profile().is_ok()`、compatibility 层用转换结果 + §7.3 词层、
   dependency 层用无环 + `to_dependency_definitions().is_ok()`、lifecycle 层用 `lifecycle_status().is_some()`、
   path_safety 层覆盖 7 个资产入口且要求 `entrypoint` 为真实文件。
6. **三个转换器 fallible 化**（additive 契约收紧）：`to_technology_profile` / `to_model_compatibility` /
   `to_dependency_definitions` 由返回裸值改为返回 `DomainResult`，非法输入不再被静默降级；`toolchain`、
   多余 `frameworks`、`build` 版本按 `<role>/<name>` 折叠进 `TechnologyProfile.additional`，
   `optionality`／`compatibilityNotes` 以 `{key}!optionality`／`{key}!compatibility` 键保留（不丢信息）。

### 交付（taskflow 侧，消除双轨）

1. `prototype/manifest.yaml` 的技术清单从 §13 扩展**收回到标准 `technology.toolchain`**（§6.2/§6.3，8 项，
   `role` 全落平台八类词表）：SQLite 的 `"3.x"` 改为 `">=3.0"`（rusqlite bundled，无钉定版），
   npm 用 `">=10"`，其余为与模板一致的钉定精确版；扩展命名空间里那份 `toolchain[]` 已删除
   （phase3 有测试断言 `ext.content.get("toolchain").is_none()`，防止回退成双轨）。
2. `phase3_prototype::execute()` 改吃 `PrototypeLoader::load(manifest, &asset_root, None)?`，**删掉**本地
   `GENERATION_CAPABILITY_VOCABULARY` 常量与自建的能力词表／入口存在性门禁（历史上与平台同构双轨）；
   转换器调用点接 `?`。报告新增 `loaded_by`／`loader_stages`／`package_hash`／`entity_id`／`validation_warnings`，
   使「装载证据」在输出里可核对，而不是只有一句通过。

### 验证（真实命令与结果）

| 命令 | 结果 |
|---|---|
| `cargo test -p modlattice-prototype` | **99 passed / 0 failed**（82 → 99，+17：loader 8 例、manifest 7 例、assets 2 例） |
| `cargo test -p taskflow --lib e2e::phase3` | **16 passed / 0 failed**（13 → 16，+3 例全为平台装载链） |
| `cargo test --workspace` | **TEST_EXIT=0**，152 行 `test result: ok`，无 FAILED／无 panic |
| `bash scripts/check.sh` | **CHECK_EXIT=0**：6/6 全绿（fixtures / xref / fmt / clippy / test / check / doc / deps），152 行 `test result: ok` 无失败；desktop feature 本机 **EXECUTED**。首轮曾因 services 测试模块只 `allow(unwrap_used)` 而报 7 条 `clippy::expect_used`（**CHECK_EXIT=101**），按 `manifest` 模块既有先例补 `expect_used` 后转绿 |
| 门禁附带 `scripts/evidence.py --f CI` | 全 workspace **2059 → 2079 passed / 0 failed**（`modlattice-prototype` 82→**99**、`taskflow` 178→**181**），`execution_id=EXEC-8e0661a-07362-080645`（`check.sh` 每轮重写 `CI-evidence.md` 并刷新该 id，以文件内最新值为准） |
| `taskflow-render ../.verify-taskflow/gen10`（全新目录） | **RENDER_EXIT=0**，**26 个产物** + `.render-record.json`，`README.md` 摘要 `0f9c81e2…` 与历史一致 |
| 同目录 `taskflow-render ../.verify-taskflow/gen10 --reuse` | **REUSE_EXIT=0**，原地重写 26 个产物；两轮记录逐条比对 `entries=26/26`、`only_in_first=0`、`only_in_reuse=0`、`hash_changed=0` → **幂等成立** |

### 变异检查（对**真实管线**注入，非测试内字符串）

上一轮的变异只证到 phase3 单测；本轮改为改磁盘 `manifest.yaml`（经 `include_str!` 重编译）后跑完整
`taskflow-golden-project-e2e`，证明守门在正式流水线上生效：

| 注入 | 结果 |
|---|---|
| `generation.capabilities` 追加词外能力 `ai-code-autofix` | **E2E_EXIT=1**，phase3 `✗`：`PrototypeLoader: manifest validation failed: $.generation.capabilities: 生成能力 'ai-code-autofix' 不在 MLT-08-02 §10.2 词表内（可接受：project-generation \| … \| build-configuration-generation）` |
| Vite 的 `role: "build-tool"` → `bundler` | **E2E_EXIT=1**：`$.technology.toolchain[4].role: 技术分类 'bundler' 不在 MLT-08-02 §6.2 词表内（可接受：language \| runtime \| framework \| build-tool \| package-manager \| database \| ui-framework \| deployment）` |
| SQLite 的 `version: ">=3.0"` → `"3.x"` | **E2E_EXIT=1**：`$.technology.toolchain[7].version: MLT-08-02 §6.4 版本约束不合法：… '3.x' 不是` —— 正是上一轮记录为「静默伪装 Exact」的那条 |
| 还原 | `cp` 回备份后 `git status --porcelain` 对该文件为空，`grep bundler\|3.x\|ai-code-autofix` 无残留 |

单测层的负例同样存在（`off_vocabulary_capability_breaks_platform_load` 等 3 例 + `loader_*` 8 例），
它们走内存串，取证快；上表三条走磁盘 + 完整流水线，证明**没有第二套判定**。

### 仍存的边界

- **Registry 装载未接线**：本轮闭合的是**本地 prototype 包**能被平台装载器按 §8.2 装载，
  `modlattice-repository`／REST 侧的 Prototype Registry（版本检索、包获取、GP-E13 Journal 摘要来源）仍未接；
  因此 `lifecycle.status` 保持 `validated`，不宣称 `published`（§12.3：Manifest 状态不替代服务端权威状态）。
- 包摘要由 `package_digest(manifest)` 算得（manifest 的 canonical 字节摘要），**不是**真实原型包
  （zip／目录）的字节摘要；等 Registry 交付包对象后需换成包字节摘要并复核 `expected_package_hash` 的使用点。
- `--reuse` 的 `trusted_digest` 仍取自驱动侧 `.render-record.json`，未接平台 Journal（同上一轮边界，未变）。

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

- **Prototype Registry 装载闭环**：本地 prototype 包已能被平台按 MLT-ARCH-008 §8.2 九阶段装载，
  `PrototypeId` 与 §4.1 人类可读 ID 的冲突已解（本轮完成）；下一步需把装载器的 Retrieve Prototype Package /
  Verify Package Hash 两阶段接到真实 Registry 包对象（仓库存储 + REST），并接上 GP-E13 Journal。
- **生成工程前端的受控执行**：把 tsc／vitest／playwright 纳入 phase5 Worker 证据链（含 GT 事件）。
- **就地更新的摘要持久化**：`trusted_digest` 已接线（本轮完成），下一步需把“上一轮生成记录”从
  驱动侧 `.render-record.json` 换成平台 GP-E13 Journal 存储，并区分**原地全量重写**与 MLT-09 增量差异生成。
- **REST 契约收口**：已完成（见下方「§1 端点接线与统一错误体收口」）；浏览器侧对四个读侧端点的真实回读仍待接。
- **Desktop 专属 CI**：三平台原生构建／启动，需图形环境，属外部阻塞。

## §1 端点接线与统一错误体收口（2026-12-21 追加）

对应计划 §五 B11「本批剩余（本机可闭合）」第 1、2 条与 §十一 A2。上一节写的「REST 契约待收口」在本节闭合；
第 3～5 条（前端受控执行、Registry 检索、`.render-record.json` 接 Journal）**本批未动**，仍列在上方「后续」。

### 接线的端点与数据源

读侧端口原先不存在，本批新增并接线（宿主不再对这些端点回 503）：

| 端点 | 端口方法 | 真实数据源 |
|---|---|---|
| `GET /executions` | `ExecutionQueryPort::list` | `executions` 表（capability／status／execution_type／时间列） |
| `GET /executions/{id}/logs` | `ExecutionQueryPort::logs` | 执行记录列 ＋ `EvidenceRepository::list_for_execution`（只报 `digest=`，不倒正文） |
| `GET /projects`、`/projects/{id}` | `AssetQueryPort::projects`／`project` | `ProjectRepository` |
| `GET /models`、`/models/{id}` | `models`／`model` | `ModelRepository` ＋ `ModelRevisionRepository` |
| `GET /schemas`、`/schemas/{id}` | `schemas`／`schema` | `SchemaRepository`（列表按 `find_by_model_type`，详情取 `SchemaDefinition`） |
| `GET /prototypes`、`/prototypes/{id}` | `prototypes`／`prototype` | `PrototypeRepository` ＋ `PrototypeVersionRepository` |
| `GET /generations`、`/generations/{id}`、`/generations/{id}/diff` | `generations`／`generation`／`generation_diff` | `GenerationRepository` ＋ `WorkspaceJournal` |
| `GET/POST /approvals*` | `ApprovalPort` | 单库 `approvals` 表（迁移 0014 补 `decided_by` 审计列） |

端口落在 `modlattice-runtime/src/queries.rs`（不放 local）：实现只依赖 `CoreRuntime` 已装配的仓储集合，
放 runtime 才能让 Local 与 Server 共用同一份查询语义（计划 §三「宿主只装配和桥接」）。中立视图与查询类型定义在
`modlattice-adapter-common/src/query_ports.rs`，REST 控制器**直接复用端口视图**（沿用 traces／approvals 的既有先例），
删除控制器内同形 struct——两处各定义一个同形结构只会让契约漂移。

### 反向删除的无来源字段（不是改名，是删）

| 字段 | 删除理由 |
|---|---|
| `ProjectDetail.model_count`／`schema_count` | `models`、`schemas` 表没有项目列，无法按项目 COUNT |
| `ProjectDetail.root_path` | 路径由宿主内容根派生，不是 `ProjectRecord` 的列（改 `null`，保留为扩展点） |
| `ModelSummary.version` | 只有 `current_revision_id` 指针 ＋ `revision_count`，修订不是版本号 |
| `SchemaSummary.name` | `schemas` 表列为 `schema_id/schema_version/model_type/status/content_digest/registered_at`，无显示名列 |
| `SchemaDetailView.content_digest`／`created_at` | 详情来自 `SchemaDefinition` 聚合，这两个值只存在于列表投影的 DB 行 |
| `PrototypeSummary.platform` | 平台属版本 Package 属性，包级无该列 |

前端 TS 契约同步删除这些字段（`apps/workbench/src/api/contracts.ts`）；`Assets.tsx` 的「平台」列改为「分类」，
模型列表改列「当前修订／修订数」。后端已删的字段若继续留在前端类型里，就是装饰性契约。

### 分页与总数纪律

- `PaginationMeta.total_count`／`total_pages` 改为 `number | null`：`null` 表示数据源未 COUNT，协议层**不推算**
  （禁止 `offset + items.len()` 冒充总数）；唯一投影处是 `pagination::paged()` ＋ `PageEnvelope`，避免七个控制器各写回填。
- 新增 `TypedQuery<T>` 提取器（`src/typed_query.rs`）＋ `From<QueryRejection> for RestError`：非法查询参数从
  **400 纯文本**改为统一 `ErrorResponse` 体＋`INVALID_ARGUMENT` 稳定码。只改响应形状，**不放宽校验**——
  `page=abc` 当 `page=1` 会让调用方以为自己看到了第一页。
- 未接线的过滤参数显式拒绝：`GET /prototypes?platform=…` → 400（静默忽略等于假装已筛）；`GET /schemas` 缺
  `category`、`GET /generations` 缺 `project_id` → 400（不给条件即跨项目读整表，单库无数据库层作用域兜底）。
- 读侧端口 `Ok(None)` 经 `error_handler::require_found()` 如实转 404，不以 `data: null` 冒充成功读取（GT-010 同类纪律）。

### 真实执行结果

| 命令 | 结果 |
|---|---|
| `cargo test -p modlattice-local --test rest_read_side_flow` | **5 passed**（本批新增套件） |
| `cargo test -p modlattice-rest` | lib **27 passed** ＋ `api_contract_flow` **4 passed** |
| `cargo test -p modlattice-local` | lib **26** ＋ `cli_rest_parity` **3** ＋ `host_http_flow` **1** ＋ `rest_genuine_flow` **2** ＋ `rest_read_side_flow` **5** = **37 passed** |
| `cd apps/workbench && npx tsc --noEmit && npx vitest run` | tsc 干净；vitest **52 passed** |
| `bash scripts/check.sh` | 退出 **0**（六步全绿）；同次 `cargo test --workspace` 经 `scripts/evidence.py --f CI` 记录为 **2128 条用例 / 2127 passed / 0 failed / 1 ignored**，`execution_id=EXEC-d905637-33121-110535`，`worktree_digest=979a42cc…`，日志 SHA-256 `6d1ddf2c…`（详 `CI-evidence.md`） |
| `cargo doc --no-deps -p modlattice-{rest,local,runtime,adapter-common}` | **unresolved link 0 条**（本批修 13 处指向不存在项的文档链接） |
| 全 workspace `cargo doc --no-deps` | 仍余 **20 条**：`modlattice-mcp` 14、`taskflow` 3、cli／desktop／repository 各 1（均本批未触碰） |

`rest_read_side_flow.rs` 的断言口径（刻意不用「端点返回 200」当通过条件）：

1. 同一宿主、同一 SQLite 库：`POST /requirements/models` 真实执行后，`GET /executions` 列出**同一** execution_id 与
   `capability_id=requirement.model.create`，`GET /executions/{id}/logs` 回读同一 `EXEC-` 前缀 ID；
2. 非法参数四例（`page=abc`／`page_size=-1`／`page=1.5`／`page=99999999999999`）逐个断言
   `content-type: application/json` ＋ `error_code=INVALID_ARGUMENT` ＋ message 含「分页参数」；同时夹取
   `page=0`／`page_size=100000` 单独取证，证明是真夹取而非丢参数；
3. 缺必填 `principal` → 400 契约体；`/executions/{未知}`、`/models/{未知}` → 404 且 `execution_id` 为 null，
   证明详情路径不是空对象兜底；
4. 七个详情端点（projects／models／schemas／prototypes／generations ×2／executions）的未知 ID 逐个回
   404 ＋ `RESOURCE_NOT_FOUND`，证明详情路径不是空对象兜底；
5. 审批：按审批人可见、他人不可见、决定权属于记录指定的审批人、已决记录不可改写（**主体级**隔离，
   **不是租户级**，见下方边界）；
6. `cli_rest_parity` 中原「`GET /models` 未接线回 503」的用例已随接线改写为**真实列表 200 ＋ 未知模型 404**；
   `POST /models/{id}/validate` 仍无真实验证接线（验证要跑 Worker，属 A4／B12-3），宿主保持 fail-closed 回 503。

### 本批仍存的边界

- **浏览器端到端未跑**：A2 出口判据原文含「在真实宿主浏览器跑通」。本轮证据是同一宿主的**真实 HTTP 边界**回读；
  workbench 侧只做了 tsc ＋ vitest 契约单测，四个读侧端点的 Playwright 主流程仍缺。
- `Monitor.tsx` 日志面板只用第一页（`page_size=50`），`has_next` 未接分页控件／自动续读。
- `RuntimeApprovalPort::list` 在单页 `has_more` 为真时报错而非伪造「无待审批」；真实审批积压需补分页端点。
- 全 workspace `cargo doc` 仍余 **20 条** unresolved link（`modlattice-mcp` 14／`taskflow` 3／cli、desktop、repository 各 1），
  均在本批未触碰的 crate，属计划 §五 B12 第 6 项 rustdoc 门禁收口，**不计入本批**。
- **本批没有任何租户级隔离证据**（原写「跨租户只见本租户」有误，已改）：实际盘点结果是
  **除 `tenants` 与 `dispatch_queue` 外，所有业务表都没有 `tenant_id` 列**，仓储端口签名也不带 `TenantId`
  （全仓仅 12 个文件提及 TenantId：kernel 身份、capability execution、dispatch 三层、security authentication、
  local governance 与两个运行时测试）。因此计划 §一 冻结选择描述的「共享 SQLite 单库＋显式 `tenant_id`＋
  应用层强制作用域」在仓储层**尚未成立**，单库下的跨租户隔离当前只存在于内容目录根
  （`<content_root>/<tenant>/<project>`）与派发队列。这属 §十一 A3 的主体工作，**不得**拿本批的主体级
  可见性用例当它已闭合。
- 跨租户越权的**逐路径仓储门禁**（§十一 A3）未做：端口内部过滤的完整性仍靠 A3 兜。

## A7 收口：Prototype Registry 权威发布与取包装载接线（2026-12-21 追加）

### 为什么这一节是「接线」而不是「补测试」

A7 之前 phase3 的装载链是**半条**：`PrototypeLoader::load` 直接从源码 `prototype/` 目录取资产，
`package_hash` 由装载方自己算出来再写进报告——相当于「自己跟自己对账」。Registry 里既没有包记录，
`manifest.lifecycle.status` 也只停在 `validated`（MLT-08-02 §12.3 明写 Manifest 状态不替代服务端权威状态）。
本轮把两个口子都接真：包正文**入库**，装载入口由 Registry 记录的 `package_ref` 解析，比对基线取**登记值**；
发布走服务端权威状态机，`PUBLISHED` 只能由库里的 `publish_version` 给出。

### 平台侧落点（提交 `84bb522`）

| 文件 | 交付 |
|---|---|
| `crates/modlattice-repository/src/prototype_repository.rs` | 端口新增 `publish_version(id, version, at)`：进入 `PUBLISHED` 的**唯一入口**（`save_version` 只能插入，重复键 `AlreadyExists`）；文档写明定义行权威状态未达 `VALIDATED` 一律 `Conflict(PrototypeState)` |
| `crates/modlattice-storage-sqlite/src/prototype_store.rs` | 条件 `UPDATE` ＋ 影响行数校验（重放发布被拒）；单测 `publish_version_advances_row_and_rejects_replay`／`publish_version_refuses_unvalidated_authority` |
| `crates/modlattice-adapter-common/src/query_ports.rs` | `PrototypePackageView` ＋ `AssetQueryPort::prototype_package`：只回引用／摘要／权威状态／`usable_for_generation`，**不**回包正文（MLT-14-02 §7.5） |
| `crates/modlattice-rest/src/{controllers/prototypes.rs,routes.rs}` | `GET /api/v1/prototypes/:id/versions/:version/package`；版本必须写确切，读侧端点不替调用方猜「最新已发布」 |
| `crates/modlattice-runtime/src/queries.rs` | 运行时把上述读端口接到 Registry 仓储 |
| `crates/modlattice-local/tests/rest_read_side_flow.rs` | `prototype_package_readback_reports_registry_authority`：真实 HTTP 边界回读，先 `VALIDATED`（`usable_for_generation=false`）后发布再读为 `true`，摘要取库内登记值 |

### 示例侧落点（提交 `d130fa3`）

- `examples/taskflow/src/e2e/phase3_registry.rs`（新建）—— `register_and_publish`：包入库 → 定义行注册 →
  以**库内定义**跑八层验证 → 状态图推进 → 登记版本行 → `publish_version` → 回读；`drive_to` 用
  `allowed_targets()` 上的 BFS 找路径，不硬编码迁移边表。重跑安全：定义行已 `PUBLISHED` 走复用分支，
  但登记摘要≠本次包摘要时 **fail-closed**，不静默复用。
- `examples/taskflow/src/e2e/phase3_prototype.rs` —— 拆出 `parse_facts()`／`build_reports()`，`execute` 收 `&CoreHost`；
  三段守卫（资产根须等于包根、入库模板数须等于声明数、装载摘要须等于登记摘要）任一不成立即失败。
  报告新增 `registry` 对象，`lifecycle_status` 换成服务端权威值，Manifest 自述另存 `lifecycle_manifest_status`，
  `loaded_from` 标为 `registry:<package_ref>`。
- `examples/taskflow/tests/prototype_registry.rs`（新建 4 例）—— 正例含「换个接入点重开库仍在发布态」；
  反例含「篡改包内容即拒装」（报 `package hash mismatch` 并保留双方取值）与「权威未成立不得发布」。
- `examples/taskflow/src/e2e/evidence_audit.rs` —— GP-E09 必填字段追加 `registry`，新增 `audit_registry_package`
  做取值核验（登记摘要 64-hex 且等于装载摘要、`authoritative_status`／`hash_check`、比对阶段文案、引用非空、
  验证层数 ≥ 8）。**证据 ID 不扩容**（BASE-04 §13），Registry 事实并进 GP-E09。

### 现场（`.verify-taskflow/a7-e2e-real`，同一宿主一次跑通）

`cargo run -p taskflow --bin taskflow-golden-project-e2e`（`MODLATTICE_TASKFLOW_REAL_BUILD=1` ＋
`MODLATTICE_TASKFLOW_REAL_FRONTEND=1`）→ **Success: true，18/18**，日志 `a7-real-bin.log`。
GP-E09 的 `registry_chain` 逐字九跳：

```text
包入库：…/examples/taskflow/prototype → prototype-packages/prototypes/taskflow-react-rust-sqlite/1.0.0
注册定义行：abfc63ef-ac55-5fa2-af4d-2df92ab33680 DRAFT，latest_version=1.0.0
八层验证通过：identity=PASS version=PASS publisher=PASS technology=PASS compatibility=PASS path_safety=PASS dependency=PASS lifecycle=PASS
权威状态推进：DRAFT → VALIDATING ／ VALIDATING → VALIDATED
登记版本行：…@1.0.0 VALIDATED
发布版本行：…@1.0.0 → PUBLISHED，published_at Some("2026-12-21T15:07:34.873932Z")
权威状态推进：VALIDATED → PUBLISHED
回读：定义行 PUBLISHED，latest_published …@1.0.0 摘要 ca970ee2…24db9c
```

库侧独立回读（`sqlite3` URI `mode=ro`，脚本 `a7-db-readback.py` → `a7-db-readback.txt`）：
`prototype_definitions.status = 'PUBLISHED'`；`prototype_versions` 行
`1.0.0 | manifest.yaml | taskflow-react-rust-sqlite/1.0.0 | ca970ee2300c0ae8…e24db9c | PUBLISHED | 2026-12-21T15:07:34.873932Z`；
包根 26 个 `.j2` ＋ `manifest.yaml` 齐备，与报告 `template_assets_count = 26` 一致。

### A7 残余边界

- **写侧治理端点未接**：发布只有仓库端口，REST 没有 `POST /prototypes/{id}/publications`；
  读侧能检索到发布事实，但外部调用方无法经 HTTP 触发发布（治理与审计口径待与 §十一 A2 的写侧收口一并裁决）。
- **包正文没有受控内容接口**：`package_ref` 目前是本地存储根下的相对路径，未接内容寻址存储／远程拉取；
  MLT-14-02 §7.5 的「按引用取内容」只落了一半（描述符可读，正文搬运仍靠文件系统）。
- **taskflow 侧不接 `AssetQueryPort`**：示例的依赖闭包不含 `modlattice-adapter-common`，为读端口测试加它
  等于新增一条依赖边（deps 门禁风险）；读侧接线由 `modlattice-local` 的真实 HTTP 用例承担。
- **Manifest 自述仍写 `validated`**：这是刻意保留的反差，用于证明报告里的 `PUBLISHED` 来自服务端而不是 Manifest；
  不得为了让两个字段相等而去改写包内容。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：留了多个 `EXEC-…` 运行编号与 `worktree_digest`，但没有 `commit_id` 字段名，判定器按缺字段处理。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `84bb522`／`d130fa3`（本批平台侧与示例侧出口提交） — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
