# MPOC-ENG · 引擎复用（转引 poc07~poc10，不重跑）（MDP2-06）

- 对应卡：MDP2-06 · 结论：**PASS** · **无任何求解器探针**；四引擎成本逐字转引既有实测。
- 引用格式即 P3~P7 回填格式（列名对齐 `ResourceBudget` 字段）。

## 四引擎成本（转引 `poc/reports/poc07~poc10`）

| 引擎 | 报告 | n | P50 | P95 | 关键限定 |
|---|---|---|---|---|---|
| Z3 | `poc07-z3-spike.md` | 21 | 29ms | 34ms | 轻档；峰值 RSS P50≈35MiB |
| Alloy | `poc08-alloy-spike.md` | 5 | ≈3742ms | ≈4858ms | **JVM 冷启动主导，非内核求解成本** |
| Lean4 | `poc10-lean4-spike.md` | 21 | 2855ms | 10589ms | 冷编译长尾（max=27940ms）；**无 mathlib** |
| TLA+/TLC | `poc09-tlaplus-spike.md` | — | **无数据** | **无数据** | **`tla2tools.jar` 不可得 → 无任何性能数据** |

## 负断言（证明未偷建 / 未重跑）

| 断言 | 实测 |
|---|---|
| `grep -rniE "z3\|alloy\|tlc\|tlaplus\|lean" model-poc/probes` 为空 | ✅ CLEAN |
| `ls poc/reports \| grep -c '^poc1[1-9]'` = 0 | ✅ 0（无偷建 poc11+） |
| 未新增求解器 crate / 依赖 | ✅ `model-poc/` 无 `Cargo.toml` |

## 诚实声明

- TLA+ 档**必须显著标注无数据**——`tla2tools.jar` 在本机不可得（homebrew-core 无匹配公式），**不得**以其他引擎外推或以「未测」冒充「测得」。
- Alloy/Lean 的绝对值由**冷启动/冷编译主导**，不代表稳态求解成本；正式预算须区分「预热」与「冷启动」两档（依 poc08/poc10 结论）。
