#!/usr/bin/env python3
"""UML/XMI 解析探针 CLI（MPOC-02）。薄封装 parse_common.parse_uml。"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_common import parse_uml, PROBE, FILES  # noqa: E402

if __name__ == "__main__":
    path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(PROBE, FILES["uml"])
    print(json.dumps(parse_uml(path), ensure_ascii=False, indent=1))
