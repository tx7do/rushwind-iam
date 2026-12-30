//! The dynamic-group rule evaluator — a faithful port of the reference's
//! `dynamic_group_rule.go`. A rule is a JSON document
//! `{"match":"all"|"any","conditions":[{"field","op","value"}]}` evaluated
//! over user attribute tuples; unknown fields fail closed.

use serde_json::Value;

/// 字段别名归一化（对齐参考实现 dynamicGroupFieldAlias）。
fn normalize_field(field: &str) -> String {
    let key = field.trim().to_ascii_lowercase();
    match key.as_str() {
        "org_unit_id" | "org_unit_ids" | "orgunit" | "org_units" => "org_unit_ids",
        "position_id" | "position_ids" | "position" => "position_ids",
        "role_id" | "role_ids" | "role" => "role_ids",
        "in_group" | "in_groups" | "group_codes" | "dynamic_group" => "in_group_codes",
        "email" | "username" | "nickname" | "realname" | "mobile" | "telephone" | "status"
        | "gender" | "id" | "tenant_id" => key.as_str(),
        _ => "",
    }
    .to_string()
}

fn is_field_supported(field: &str) -> bool {
    matches!(
        field,
        "org_unit_ids"
            | "position_ids"
            | "role_ids"
            | "in_group_codes"
            | "email"
            | "username"
            | "nickname"
            | "realname"
            | "mobile"
            | "telephone"
            | "status"
            | "gender"
            | "id"
            | "tenant_id"
    )
}

fn is_op_supported(op: &str) -> bool {
    matches!(
        op,
        "eq" | "ne"
            | "in"
            | "not_in"
            | "contains"
            | "starts_with"
            | "ends_with"
            | "exists"
            | "gt"
            | "gte"
            | "lt"
            | "lte"
            | "regex"
    )
}

/// 解析并校验规则 JSON；非法规则返回 Err（Create/Update 时 400，重算时跳过）。
pub fn parse_rule(raw: &str) -> Result<DynamicGroupRule, String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| format!("invalid rule json: {e}"))?;
    let obj = v.as_object().ok_or("rule must be a json object")?;
    let mode = obj
        .get("match")
        .and_then(|m| m.as_str())
        .unwrap_or("all")
        .to_ascii_lowercase();
    let match_mode = match mode.as_str() {
        "" | "all" => "all",
        "any" => "any",
        other => return Err(format!("unsupported match mode {other}")),
    };
    let mut conditions = Vec::new();
    if let Some(arr) = obj.get("conditions").and_then(|c| c.as_array()) {
        for (i, item) in arr.iter().enumerate() {
            let c = item
                .as_object()
                .ok_or(format!("condition[{i}] not an object"))?;
            let field = c
                .get("field")
                .and_then(|f| f.as_str())
                .ok_or(format!("condition[{i}]: field is required"))?
                .trim()
                .to_ascii_lowercase();
            let op = c
                .get("op")
                .and_then(|o| o.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let normalized = normalize_field(&field);
            if normalized.is_empty() || !is_field_supported(&normalized) {
                return Err(format!("condition[{i}]: unsupported field {field}"));
            }
            if !is_op_supported(&op) {
                return Err(format!("condition[{i}]: unsupported op {op}"));
            }
            conditions.push(DynamicGroupRuleCondition {
                field: normalized,
                op,
                value: c.get("value").cloned(),
            });
        }
    }
    if conditions.is_empty() {
        return Err("rule requires at least one condition".to_string());
    }
    Ok(DynamicGroupRule {
        match_mode: match_mode.to_string(),
        conditions,
    })
}

pub struct DynamicGroupRule {
    pub match_mode: String,
    pub conditions: Vec<DynamicGroupRuleCondition>,
}

pub struct DynamicGroupRuleCondition {
    pub field: String,
    pub op: String,
    pub value: Option<Value>,
}

/// 参与规则求值的用户属性元组（仅求值所需字段；多值字段为 Vec）。
#[derive(Default, Clone)]
pub struct EvalUser {
    pub id: i64,
    pub tenant_id: i64,
    pub username: String,
    pub nickname: String,
    pub realname: String,
    pub email: String,
    pub mobile: String,
    pub telephone: String,
    pub status: String,
    pub gender: String,
    pub org_unit_ids: Vec<i64>,
    pub position_ids: Vec<i64>,
    pub role_ids: Vec<i64>,
    /// 嵌套组条件（in_group_codes）的成员资格：已物化 DYNAMIC 绑定反查的组编码。
    pub in_group_codes: Vec<String>,
}

impl DynamicGroupRule {
    /// 求值：any = 至少一条命中；all（默认）= 全部命中。空条件不命中（fail-closed）。
    pub fn matches(&self, user: &EvalUser) -> bool {
        if self.conditions.is_empty() {
            return false;
        }
        let matched = self
            .conditions
            .iter()
            .filter(|c| condition_matches(c, user))
            .count();
        if self.match_mode == "any" {
            matched > 0
        } else {
            matched == self.conditions.len()
        }
    }
}

fn scalar_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn string_set(v: &Value) -> std::collections::HashSet<String> {
    match v {
        Value::Array(arr) => arr.iter().map(scalar_string).collect(),
        other => {
            let s = scalar_string(other);
            if s.is_empty() {
                Default::default()
            } else {
                [s].into_iter().collect()
            }
        }
    }
}

fn bool_value(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::String(s) => s == "true" || s == "1",
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        _ => false,
    }
}

fn float_value(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

fn user_field_values(user: &EvalUser, field: &str) -> Vec<String> {
    match field {
        "id" if user.id > 0 => vec![user.id.to_string()],
        "tenant_id" if user.tenant_id > 0 => vec![user.tenant_id.to_string()],
        "username" if !user.username.is_empty() => vec![user.username.clone()],
        "nickname" if !user.nickname.is_empty() => vec![user.nickname.clone()],
        "realname" if !user.realname.is_empty() => vec![user.realname.clone()],
        "email" if !user.email.is_empty() => vec![user.email.clone()],
        "mobile" if !user.mobile.is_empty() => vec![user.mobile.clone()],
        "telephone" if !user.telephone.is_empty() => vec![user.telephone.clone()],
        "status" => vec![user.status.clone()],
        "gender" => vec![user.gender.clone()],
        "org_unit_ids" => user.org_unit_ids.iter().map(|v| v.to_string()).collect(),
        "position_ids" => user.position_ids.iter().map(|v| v.to_string()).collect(),
        "role_ids" => user.role_ids.iter().map(|v| v.to_string()).collect(),
        "in_group_codes" => user.in_group_codes.clone(),
        _ => Vec::new(),
    }
}

fn condition_matches(c: &DynamicGroupRuleCondition, user: &EvalUser) -> bool {
    let values = user_field_values(user, &c.field);
    if values.is_empty() {
        // exists：字段缺失 false；ne：字段缺失视为不相等
        return c.op == "ne" && c.value.is_some();
    }
    match c.op.as_str() {
        "exists" => c.value.as_ref().map(bool_value).unwrap_or(false),
        "eq" => {
            let want = c.value.as_ref().map(scalar_string).unwrap_or_default();
            values.contains(&want)
        }
        "ne" => {
            let want = c.value.as_ref().map(scalar_string).unwrap_or_default();
            values.iter().all(|v| *v != want)
        }
        "in" => {
            let wants = string_set(c.value.as_ref().unwrap_or(&Value::Null));
            values.iter().any(|v| wants.contains(v))
        }
        "not_in" => {
            let wants = string_set(c.value.as_ref().unwrap_or(&Value::Null));
            values.iter().all(|v| !wants.contains(v))
        }
        "contains" => {
            let want = c.value.as_ref().map(scalar_string).unwrap_or_default();
            values.iter().any(|v| v.contains(&want))
        }
        "starts_with" => {
            let want = c.value.as_ref().map(scalar_string).unwrap_or_default();
            values.iter().any(|v| v.starts_with(&want))
        }
        "ends_with" => {
            let want = c.value.as_ref().map(scalar_string).unwrap_or_default();
            values.iter().any(|v| v.ends_with(&want))
        }
        "gt" | "gte" | "lt" | "lte" => {
            let Some(want) = c.value.as_ref().and_then(float_value) else {
                return false;
            };
            values.iter().any(|v| {
                v.parse::<f64>()
                    .map(|got| match c.op.as_str() {
                        "gt" => got > want,
                        "gte" => got >= want,
                        "lt" => got < want,
                        _ => got <= want,
                    })
                    .unwrap_or(false)
            })
        }
        // 编译失败视为不命中（脏规则不放行）
        "regex" => {
            let pattern = c.value.as_ref().map(scalar_string).unwrap_or_default();
            match regex::Regex::new(&pattern) {
                Ok(re) => values.iter().any(|v| re.is_match(v)),
                Err(_) => false,
            }
        }
        _ => false,
    }
}
