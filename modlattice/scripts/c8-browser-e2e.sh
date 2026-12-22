#!/usr/bin/env bash
# C8 取证编排（B11 §1 主流程浏览器端到端）：真实 Local 宿主 + Playwright 四步链全真实退出码。
# 纪律：只认真实退出码；任一前置不满足即失败，不跳过冒充通过；数据目录临时，绝不污染仓库。
# 用法：先 `cargo build -p modlattice-local` 与 `cargo build -p taskflow --bin taskflow-render`，
# 再 `bash scripts/c8-browser-e2e.sh`。
set -u
cd "$(dirname "$0")/.." || exit 95   # 定位到 modlattice 根
BIN="$(pwd)/target/debug/modlattice-local"
RENDER_BIN="$(pwd)/target/debug/taskflow-render"
WORKBENCH="$(pwd)/apps/workbench"
SITE="$(mktemp -d /tmp/mlt-c8-site.XXXXXX)"
HOST_LOG="$SITE/host.log"
ORIGIN="http://127.0.0.1:5173"
PORT="${C8_PORT:-3847}"
BASE="http://127.0.0.1:${PORT}"

[ -x "$BIN" ] || { echo "NO_SERVE_BINARY (先 cargo build -p modlattice-local)"; exit 95; }

# 只读回读取值：优先 `mode=ro` URI 连接。实测发现一个真实现状：刚写完的 WAL 模式库
# 在 -shm 尚未建立时，只读 URI 连接会报 `unable to open database file`（不是库不可读）。
# 因此允许回退到普通连接但只跑 SELECT——不写入、不改 schema，回读语义不变；
# 回读时显式记账（走 stderr，不得混进被捕获的取值里），不把「取不到 ID」当成「库里没记录」。
ro_query() {
  local db="$1" sql="$2" out
  out="$(sqlite3 "file:$db?mode=ro" "$sql" 2>/dev/null)"
  if [ -z "$out" ]; then
    out="$(sqlite3 "$db" "$sql" 2>/dev/null)"
    [ -n "$out" ] && echo "note: 只读 URI 连接未就绪，已用仅 SELECT 的普通连接回读 $db" >&2
  fi
  printf '%s' "$out"
}

echo "== 步骤 0：生成段前置——同一 repo.db 里落一条真实 generation_records =="
# 「每步后 repo.db 只读回读持久对象」要求生成段确有真实持久对象可读。Local 侧没有生成写侧
# 端点（POST /generations/plan|run 恒 503，属未裁决的写侧特性，本脚本不伪造也不绕过），因此
# 用平台既有生成引擎（正式渲染入口 taskflow-render → GenerationRepository::save_record）把
# 本轮生成事实真的写进 serve 即将打开的同一个 SQLite 文件；浏览器侧读的仍是真实 Local 读侧端点。
[ -x "$RENDER_BIN" ] || { echo "NO_RENDER_BINARY (先 cargo build -p taskflow --bin taskflow-render)"; exit 95; }
"$RENDER_BIN" "$SITE/.modlattice" > "$SITE/render.log" 2>&1
RENDER_EXIT=$?
echo "RENDER_EXIT=$RENDER_EXIT"; tail -3 "$SITE/render.log"
SEED_DB="$SITE/.modlattice/repo.db"
if [ "$RENDER_EXIT" != 0 ] || [ ! -f "$SEED_DB" ]; then
  echo "GENERATION_SEED_FAILED (exit=$RENDER_EXIT db=$SEED_DB)"; exit 91
fi
# 取 ID 只跑 SELECT（写侧已由上一步真实完成）：不得为了取证而补写任何行。
GEN_ID="$(ro_query "$SEED_DB" "SELECT request_id FROM generation_records ORDER BY record_id DESC LIMIT 1;")"
GEN_PROJECT="$(ro_query "$SEED_DB" "SELECT project_id FROM generation_records ORDER BY record_id DESC LIMIT 1;")"
if [ -z "$GEN_ID" ] || [ -z "$GEN_PROJECT" ]; then
  echo "GENERATION_SEED_NOT_READABLE (id=$GEN_ID project=$GEN_PROJECT)"; exit 91
fi
# 形状校验：request_id 固定为 `gen-<UUIDv7>`、project_id 为 UUIDv7。一旦回读结果里混进
# 非 ID 文本（如日志泄进变量），必须在这里拦住，而不是把脏值递经浏览器去验一个不存在的记录。
case "$GEN_ID" in
  gen-*) ;;
  *) echo "GENERATION_ID_SHAPE_UNEXPECTED (id=$GEN_ID)"; exit 91 ;;
esac
case "$GEN_PROJECT" in
  [0-9a-f]*) ;;
  *) echo "PROJECT_ID_SHAPE_UNEXPECTED (project=$GEN_PROJECT)"; exit 91 ;;
esac
echo "生成段真实记录：request_id=$GEN_ID project_id=$GEN_PROJECT"

echo "== 步骤 1：typecheck（tsc --noEmit）=="
( cd "$WORKBENCH" && npm run --silent typecheck ) > "$SITE/typecheck.log" 2>&1
TSC_EXIT=$?
echo "TSC_EXIT=$TSC_EXIT"; tail -8 "$SITE/typecheck.log"

echo "== 步骤 2：单元测试（vitest run）=="
( cd "$WORKBENCH" && npm run --silent test ) > "$SITE/vitest.log" 2>&1
VITEST_EXIT=$?
echo "VITEST_EXIT=$VITEST_EXIT"; tail -8 "$SITE/vitest.log"

echo "== 步骤 3：生产构建（vite build）=="
( cd "$WORKBENCH" && npm run --silent build ) > "$SITE/build.log" 2>&1
BUILD_EXIT=$?
echo "BUILD_EXIT=$BUILD_EXIT"; tail -6 "$SITE/build.log"

echo "== 步骤 4a：启动真实 Local 宿主 @ $BASE (data=$SITE/.modlattice) =="
( cd "$SITE" && MODLATTICE_CORS_ALLOWED_ORIGINS="$ORIGIN" exec "$BIN" serve ) > "$HOST_LOG" 2>&1 &
HOST_PID=$!
echo "HOST_PID=$HOST_PID"
READY=0
for _ in $(seq 1 40); do
  code=$(curl -s -o /dev/null -w '%{http_code}' "$BASE/api/v1/prototypes" 2>/dev/null || echo 000)
  if [ "$code" != "000" ]; then READY=1; echo "host ready (http $code)"; break; fi
  sleep 0.5
done
if [ "$READY" != 1 ]; then
  echo "HOST_NOT_READY"; echo "---host.log---"; cat "$HOST_LOG"; kill "$HOST_PID" 2>/dev/null; exit 90
fi

echo "== 步骤 4b：Playwright 浏览器端到端（真实宿主 HTTP）=="
( cd "$WORKBENCH" && MODLATTICE_E2E_BASE_URL="$BASE" \
    MODLATTICE_E2E_GENERATION_ID="$GEN_ID" MODLATTICE_E2E_PROJECT_ID="$GEN_PROJECT" \
    npm run --silent e2e ) > "$SITE/e2e.log" 2>&1
E2E_EXIT=$?
echo "E2E_EXIT=$E2E_EXIT"; tail -30 "$SITE/e2e.log"

echo "== 步骤 5：主实例退役前回读 repo.db 持久对象（只读连接）=="
DB="$SITE/.modlattice/repo.db"
[ -f "$DB" ] || DB="$SITE/repo.db"
if [ -f "$DB" ]; then
  echo "db=$DB"
  # 需求建模段经共享能力入口真实写库 → models/model_revisions/executions；审批段空宿主 honest 0。
  # 生成段的 generation_records 由步骤 0 的真实生成写入，浏览器再经读侧端点回读。
  sqlite3 "file:$DB?mode=ro" "SELECT 'models', count(*) FROM models; \
    SELECT 'model_revisions', count(*) FROM model_revisions; \
    SELECT 'executions', count(*) FROM executions; \
    SELECT 'approvals', count(*) FROM approvals; \
    SELECT 'generation_records', count(*) FROM generation_records;" 2>&1 | head -10 || echo "SQLITE_READBACK_FAILED"
  echo "-- 生成段索引明细（request_id / success / journal_ref）--"
  sqlite3 "file:$DB?mode=ro" "SELECT request_id, success, journal_ref FROM generation_records;" 2>&1 | head -5 || echo "SQLITE_GENERATION_DETAIL_FAILED"
  echo "-- 真实执行副作用（capability 与终态）--"
  sqlite3 "file:$DB?mode=ro" "SELECT capability_id, status FROM executions ORDER BY rowid;" 2>&1 | head || echo "SQLITE_EXEC_DETAIL_FAILED"
else
  echo "NO_REPO_DB (site tree:)"; find "$SITE" -maxdepth 2 -name '*.db' 2>/dev/null | head
fi

echo "== 关闭宿主 =="
kill "$HOST_PID" 2>/dev/null; wait "$HOST_PID" 2>/dev/null

echo "SUMMARY RENDER_EXIT=$RENDER_EXIT TSC_EXIT=$TSC_EXIT VITEST_EXIT=$VITEST_EXIT BUILD_EXIT=$BUILD_EXIT E2E_EXIT=$E2E_EXIT"
echo "SITE=$SITE"
[ "$RENDER_EXIT" = 0 ] && [ "$TSC_EXIT" = 0 ] && [ "$VITEST_EXIT" = 0 ] \
  && [ "$BUILD_EXIT" = 0 ] && [ "$E2E_EXIT" = 0 ] \
  && { echo "C8_CHAIN_ALL_GREEN=1"; exit 0; } || { echo "C8_CHAIN_ALL_GREEN=0"; exit 1; }
