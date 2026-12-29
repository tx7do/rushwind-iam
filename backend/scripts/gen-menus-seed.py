#!/usr/bin/env python3
# gen-menus-seed.py — 把 go-wind-iam 的 DefaultMenus（pkg/constants/default_data.go
# 的 Go 字面量）转换为本仓 sql/menus-seed.sql（INSERT 语句，bootstrap 嵌入）。
#
#   用法：python3 scripts/gen-menus-seed.py
#       （默认读 D:/GoProject/go-wind-iam/backend/pkg/constants/default_data.go，
#         可用 GOWIND_IAM_CONSTANTS 覆盖；输出 backend/sql/menus-seed.sql）
#
# 幂等：输出确定性（同输入同输出）。字段映射：
#   Type  Menu_* 枚举 → CATALOG/MENU/BUTTON/EMBEDDED/LINK（varchar）
#   Status Menu_ON/OFF → ON/OFF（缺省 ON）
#   Meta  → jsonb（camelCase 键：order/title/icon/authority/hideInMenu/
#           affixTab/keepAlive——与 BFF menu_meta 映射器对齐）
import io
import json
import os
import re

SRC = os.environ.get(
    "GOWIND_IAM_CONSTANTS",
    "D:/GoProject/go-wind-iam/backend/pkg/constants/default_data.go",
)
OUT = os.path.join(os.path.dirname(__file__), "..", "sql", "menus-seed.sql")

TYPE_ENUM = {
    "Menu_CATALOG": "CATALOG",
    "Menu_MENU": "MENU",
    "Menu_BUTTON": "BUTTON",
    "Menu_EMBEDDED": "EMBEDDED",
    "Menu_LINK": "LINK",
}

META_STR_KEYS = ["Title", "Icon", "ActiveIcon", "IframeSrc", "Link", "Badge"]
META_BOOL_KEYS = ["HideInMenu", "HideInTab", "HideInBreadcrumb",
                  "HideChildrenInMenu", "KeepAlive", "AffixTab"]


def camel(name: str) -> str:
    return name[:1].lower() + name[1:]


def go_int(expr: str) -> int:
    # 只取 int64(...) 括号内的数字（裸 \d+ 会命中 int64 的 64）。
    m = re.search(r"int(?:32|64)\((-?\d+)\)", expr)
    return int(m.group(1)) if m else 0


def go_str(expr: str) -> str:
    m = re.search(r'"([^"]*)"', expr)
    return m.group(1) if m else ""


def enum_name(expr: str) -> str:
    m = re.search(r"(Menu_[A-Z]+)", expr)
    return m.group(1) if m else ""


def parse_entries(body: str) -> list:
    """行状态机：切顶层条目（tab 缩进约定——条目体 `\t\t`，条目闭 `\t},`，
    Meta 体 `\t\t\t`，Meta 闭 `\t\t},`）。"""
    entries = []
    cur = {}
    meta = {}
    in_meta = False
    started = False
    for raw in body.split("\n"):
        line = raw.rstrip()
        stripped = line.strip()
        if not started:
            if stripped == "{":
                started = True
                cur, meta, in_meta = {}, {}, False
            continue
        if in_meta:
            if stripped == "},":  # meta 闭合（\t\t},）
                in_meta = False
                cur["Meta"] = meta
                continue
            fm = re.match(r"(\w+):\s*(.+?),?\s*$", stripped)
            if fm:
                key, expr = fm.group(1), fm.group(2)
                if key == "Authority":
                    meta["authority"] = re.findall(r'"([^"]*)"', expr)
                elif key == "Order":
                    meta["order"] = go_int(expr)
                elif key in META_STR_KEYS and go_str(expr):
                    meta[camel(key)] = go_str(expr)
                elif key in META_BOOL_KEYS:
                    meta[camel(key)] = "true" in expr
            continue
        if stripped == "},":  # 条目闭合（\t},）
            entries.append(cur)
            started = False
            continue
        if stripped == "{":  # 相邻条目开始
            cur, meta, in_meta = {}, {}, False
            continue
        if "Meta: &resourceV1.MenuMeta{" in stripped:
            in_meta = True
            continue
        fm = re.match(r"(\w+):\s*(.+?),?\s*$", stripped)
        if fm:
            cur[fm.group(1)] = fm.group(2).strip()
    return entries


def q(v: str) -> str:
    return "'" + v.replace("'", "''") + "'"


def main() -> None:
    src = io.open(SRC, encoding="utf-8").read()
    m = re.search(r"var DefaultMenus = \[\]\*resourceV1\.Menu\{(.*?)\n\}\n", src, re.S)
    if not m:
        raise SystemExit("DefaultMenus block not found")
    entries = parse_entries(m.group(1))
    if len(entries) < 55:
        raise SystemExit(f"expected ~61 menu entries, parsed {len(entries)}")

    lines = [
        "-- 菜单种子（admin-react 路由树；自 go-wind-iam DefaultMenus 转换，",
        "-- scripts/gen-menus-seed.py 产物，勿手改）。",
        "",
    ]
    for kv in entries:
        mid = go_int(kv.get("Id", "0"))
        parent_raw = kv.get("ParentId", "nil")
        parent = None if parent_raw == "nil" else go_int(parent_raw)
        typ = TYPE_ENUM.get(enum_name(kv.get("Type", "")), "MENU")
        status = "OFF" if "OFF" in enum_name(kv.get("Status", "Menu_ON")) else "ON"
        name = go_str(kv.get("Name", '""'))
        path = go_str(kv.get("Path", '""'))
        redirect = go_str(kv.get("Redirect", '""')) if "Redirect" in kv else None
        component = go_str(kv.get("Component", '""')) if "Component" in kv else None
        meta = kv.get("Meta")
        lines.append(
            "INSERT INTO sys_menus (id, parent_id, \"type\", status, name, path,"
            " redirect, component, meta, created_at, updated_at) VALUES ("
            + ", ".join(
                [
                    str(mid),
                    "NULL" if parent is None else str(parent),
                    q(typ),
                    q(status),
                    q(name),
                    q(path),
                    "NULL" if not redirect else q(redirect),
                    "NULL" if not component else q(component),
                    "NULL" if meta is None else q(json.dumps(meta, ensure_ascii=False, separators=(",", ":"))),
                    "now()",
                    "now()",
                ]
            )
            + ");"
        )
    lines.append("")
    lines.append("SELECT setval(pg_get_serial_sequence('sys_menus','id'), (SELECT MAX(id) FROM sys_menus));")
    lines.append("")

    io.open(OUT, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print(f"wrote {OUT} ({len(entries)} rows)")


if __name__ == "__main__":
    main()
