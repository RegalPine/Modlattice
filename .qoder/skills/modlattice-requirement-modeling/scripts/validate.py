#!/usr/bin/env python3
"""离线校验 requirement-specs.json 是否满足 Modlattice 权威 schema。

仅用 Python 标准库：直读仓库内 requirement.schema.json 的 jsonSchema 段，
以通用子集解释器（type/required/enum/properties/additionalProperties/
items/minItems/minLength/pattern/$ref）复检全部实例，并附加
MLT-05-03 §11.3 语义规则：waiver 只允许出现在 status=WAIVED 的 AC 上。

用法: python3 validate.py <交付目录>   (目录内需含 requirement-specs.json)
"""
import json
import os
import re
import sys

# 仓库根：本脚本位于 <root>/.qoder/skills/<skill>/scripts/
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.abspath(os.path.join(SCRIPT_DIR, *[os.pardir] * 4))
SCHEMA_PATH = os.path.join(
    REPO_ROOT, "modlattice", "crates", "modlattice-requirement",
    "schemas", "requirement.schema.json")

TYPE_CHECKS = {
    "object": lambda v: isinstance(v, dict),
    "array": lambda v: isinstance(v, list),
    "string": lambda v: isinstance(v, str),
    "integer": lambda v: isinstance(v, int) and not isinstance(v, bool),
    "number": lambda v: isinstance(v, (int, float)) and not isinstance(v, bool),
    "boolean": lambda v: isinstance(v, bool),
    "null": lambda v: v is None,
}


def validate(value, schema, root, path, errors):
    ref = schema.get("$ref")
    if ref:
        node = root
        for part in ref.lstrip("#/").split("/"):
            node = node[part]
        validate(value, node, root, path, errors)
        return
    t = schema.get("type")
    if t and not TYPE_CHECKS[t](value):
        errors.append(f"{path}: 类型应为 {t}")
        return
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: 值 {value!r} 不在枚举 {schema['enum']}")
    if isinstance(value, str):
        if "minLength" in schema and len(value) < schema["minLength"]:
            errors.append(f"{path}: 长度 < minLength={schema['minLength']}")
        if "pattern" in schema and not re.search(schema["pattern"], value):
            errors.append(f"{path}: 不匹配 pattern {schema['pattern']}")
    if isinstance(value, dict):
        for req in schema.get("required", []):
            if req not in value:
                errors.append(f"{path}: 缺少必填字段 {req!r}")
        props = schema.get("properties", {})
        if schema.get("additionalProperties") is False:
            for k in value:
                if k not in props:
                    errors.append(f"{path}: 出现未定义字段 {k!r}（additionalProperties=false）")
        for k, v in value.items():
            if k in props:
                validate(v, props[k], root, f"{path}.{k}", errors)
    if isinstance(value, list):
        if "minItems" in schema and len(value) < schema["minItems"]:
            errors.append(f"{path}: 元素数 < minItems={schema['minItems']}")
        items = schema.get("items")
        if items:
            for i, v in enumerate(value):
                validate(v, items, root, f"{path}[{i}]", errors)


def check_waiver_binding(specs, errors):
    """MLT-05-03 §11.3: waiver ⟺ AC.status=WAIVED 双向绑定。"""
    for i, spec in enumerate(specs):
        rid = spec.get("identity", {}).get("requirementId", f"#{i}")
        for ac in spec.get("acceptanceCriteria", []):
            has_w, is_w = "waiver" in ac, ac.get("status") == "WAIVED"
            if has_w and not is_w:
                errors.append(f"{rid} AC {ac.get('id')}: 带 waiver 但 status≠WAIVED")
            if is_w and not has_w:
                errors.append(f"{rid} AC {ac.get('id')}: status=WAIVED 但缺 waiver 记录")


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    specs_path = os.path.join(sys.argv[1], "requirement-specs.json")
    if not os.path.exists(SCHEMA_PATH):
        print(f"错误: 找不到权威 schema: {SCHEMA_PATH}")
        return 2
    if not os.path.exists(specs_path):
        print(f"错误: 找不到实例文件: {specs_path}")
        return 2
    schema = json.load(open(SCHEMA_PATH))["jsonSchema"]
    specs = json.load(open(specs_path))
    if not isinstance(specs, list):
        specs = specs.get("specs", [])
    errors = []
    for i, spec in enumerate(specs):
        validate(spec, schema, schema, f"specs[{i}]", errors)
    check_waiver_binding(specs, errors)
    print(f"schema: {SCHEMA_PATH}")
    print(f"instances: {len(specs)} 条")
    if errors:
        print(f"发现 {len(errors)} 处违规:")
        for e in errors:
            print("  ✗", e)
        return 1
    print("全部 requirement.spec 实例通过 schema 硬约束 + waiver 双向绑定校验 ✅")
    return 0


if __name__ == "__main__":
    sys.exit(main())
