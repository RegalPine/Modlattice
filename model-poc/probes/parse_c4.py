#!/usr/bin/env python3
"""C4 (Structurizr) 解析探针 CLI（MPOC-04）。薄封装 parse_common.parse_c4。

用法: parse_c4.py [input_json] [output_digest_json]
  - 无 output 时把完整解析结果打印到 stdout；
  - 有 output 时把 {identities_digest, element_count, unknown_count} 摘要写入该文件
    （供双进程身份稳定性探针逐字节比对落盘产物，而非内存对象自等）。
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_common import parse_c4, PROBE, FILES  # noqa: E402

if __name__ == "__main__":
    inp = sys.argv[1] if len(sys.argv) > 1 else os.path.join(PROBE, FILES["c4"])
    out = sys.argv[2] if len(sys.argv) > 2 else None
    r = parse_c4(inp)
    if out:
        summary = {k: r[k] for k in ("fixture", "element_count", "identities_digest", "unknown_count")}
        with open(out, "w", encoding="utf-8") as fh:
            json.dump(summary, fh, ensure_ascii=False, sort_keys=True)
    else:
        print(json.dumps(r, ensure_ascii=False, indent=1))
