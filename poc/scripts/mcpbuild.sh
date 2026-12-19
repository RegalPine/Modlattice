#!/usr/bin/env bash
# POC-05 MCP SDK 候选对比维度：feature 组合与「手写 JSON-RPC 基线」的冷编译/体积/依赖节点。
#
# 方法：在 $TMPDIR 为每个候选建一个只含 `fn main(){}` 的探针 crate（--offline，
# 复用本地 registry 缓存）。数值含探针自身与 cargo 固定开销，仅用于候选间**相对**对比，
# 不构成绝对性能结论（阶段 0 纪律，见 poc/reports/poc05-agent-mcp-spike.md §6）。
set -uo pipefail
root="${TMPDIR:-/tmp}/poc05-mcpbuild"
rm -rf "$root"

mk() {
  # $1=目录名 $2=dependencies 段
  mkdir -p "$root/$1/src"
  printf 'fn main(){}\n' >"$root/$1/src/main.rs"
  {
    printf '[package]\nname="probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\n'
    printf '%b\n' "$2"
  } >"$root/$1/Cargo.toml"
}

# 基线：不用任何 MCP SDK，手写 JSON-RPC 2.0 消息帧所需的最小依赖集。
mk baseline 'serde_json="1"\ntokio={version="1",features=["rt","macros","io-util"]}'
# 候选 1：rmcp 仅 server（阶段 3 MCP Server 的最小面）
mk rmcp-server 'rmcp={version="3",features=["server"]}'
# 候选 2：rmcp server+client+macros（本 spike 实际使用的组合）
mk rmcp-full 'rmcp={version="3",features=["server","client","macros"]}'
# 候选 3：rmcp server 但关闭 schemars/macros 相关可选件，测 Schema 派生的成本
mk rmcp-server-nomacro 'rmcp={version="3",default-features=false,features=["server","transport-async-rw"]}'

for d in baseline rmcp-server rmcp-full rmcp-server-nomacro; do
  out="$root/target-$d"
  rm -rf "$out"
  s=$(date +%s)
  (cd "$root/$d" && CARGO_TARGET_DIR="$out" cargo build --offline --quiet >/dev/null 2>&1)
  rc=$?
  e=$(date +%s)
  sz=$(du -sm "$out" 2>/dev/null | cut -f1)
  nodes=$(cd "$root/$d" && cargo tree -e normal --prefix none 2>/dev/null | awk 'NF' | sed 's/ .*//' | sort -u | wc -l | tr -d ' ')
  echo "COLD $d = $((e - s))s  target=${sz}MiB  nodes=$nodes  rc=$rc"
done
