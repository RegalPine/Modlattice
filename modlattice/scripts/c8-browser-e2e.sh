#!/usr/bin/env bash
# C8 取证编排（B11 §1 主流程浏览器端到端）：真实 Local 宿主 + Playwright 四步链全真实退出码。
# 纪律：只认真实退出码；任一前置不满足即失败，不跳过冒充通过；数据目录临时，绝不污染仓库。
# 用法：先 `cargo build -p modlattice-local`，再 `bash scripts/c8-browser-e2e.sh`。
set -u
cd "$(dirname "$0")/.." || exit 95   # 定位到 modlattice 根
BIN="$(pwd)/target/debug/modlattice-local"
WORKBENCH="$(pwd)/apps/workbench"
SITE="$(mktemp -d /tmp/mlt-c8-site.XXXXXX)"
HOST_LOG="$SITE/host.log"
ORIGIN="http://127.0.0.1:5173"
PORT="${C8_PORT:-3847}"
BASE="http://127.0.0.1:${PORT}"

[ -x "$BIN" ] || { echo "NO_SERVE_BINARY (先 cargo build -p modlattice-local)"; exit 95; }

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
( cd "$WORKBENCH" && MODLATTICE_E2E_BASE_URL="$BASE" npm run --silent e2e ) > "$SITE/e2e.log" 2>&1
E2E_EXIT=$?
echo "E2E_EXIT=$E2E_EXIT"; tail -30 "$SITE/e2e.log"

echo "== 步骤 5：主实例退役前回读 repo.db 持久对象（只读连接）=="
DB="$SITE/.modlattice/repo.db"
[ -f "$DB" ] || DB="$SITE/repo.db"
if [ -f "$DB" ]; then
  echo "db=$DB"
  # 需求建模段经共享能力入口真实写库 → models/model_revisions/executions；审批段空宿主 honest 0。
  sqlite3 "file:$DB?mode=ro" "SELECT 'models', count(*) FROM models; \
    SELECT 'model_revisions', count(*) FROM model_revisions; \
    SELECT 'executions', count(*) FROM executions; \
    SELECT 'approvals', count(*) FROM approvals;" 2>&1 | head -10 || echo "SQLITE_READBACK_FAILED"
  echo "-- 真实执行副作用（capability 与终态）--"
  sqlite3 "file:$DB?mode=ro" "SELECT capability_id, status FROM executions ORDER BY rowid;" 2>&1 | head || echo "SQLITE_EXEC_DETAIL_FAILED"
else
  echo "NO_REPO_DB (site tree:)"; find "$SITE" -maxdepth 2 -name '*.db' 2>/dev/null | head
fi

echo "== 关闭宿主 =="
kill "$HOST_PID" 2>/dev/null; wait "$HOST_PID" 2>/dev/null

echo "SUMMARY TSC_EXIT=$TSC_EXIT VITEST_EXIT=$VITEST_EXIT BUILD_EXIT=$BUILD_EXIT E2E_EXIT=$E2E_EXIT"
echo "SITE=$SITE"
[ "$TSC_EXIT" = 0 ] && [ "$VITEST_EXIT" = 0 ] && [ "$BUILD_EXIT" = 0 ] && [ "$E2E_EXIT" = 0 ] && { echo "C8_CHAIN_ALL_GREEN=1"; exit 0; } || { echo "C8_CHAIN_ALL_GREEN=0"; exit 1; }
