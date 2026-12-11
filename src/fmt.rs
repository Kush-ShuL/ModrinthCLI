use serde_json::Value;

pub fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn n(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn list(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

fn day(v: &Value, key: &str) -> String {
    s(v, key).chars().take(10).collect()
}

fn row(label: &str, value: impl AsRef<str>) {
    let value = value.as_ref();
    if !value.is_empty() {
        println!("{label:<8}{value}");
    }
}

pub fn search(v: &Value) {
    let hits = v["hits"].as_array().cloned().unwrap_or_default();
    println!("共 {} 个结果，显示 {} 个", n(v, "total_hits"), hits.len());
    for h in &hits {
        println!(
            "\n{}  ({})  {}  下载 {}",
            s(h, "title"),
            s(h, "slug"),
            s(h, "project_type"),
            n(h, "downloads")
        );
        println!("  {}", s(h, "description"));
    }
}

pub fn project(v: &Value) {
    println!("{}", s(v, "title"));
    row("简介", s(v, "description"));
    row("标识", s(v, "slug"));
    row("ID", s(v, "id"));
    row("类型", s(v, "project_type"));
    row("状态", s(v, "status"));
    row("下载", n(v, "downloads").to_string());
    row("关注", n(v, "followers").to_string());
    row("分类", list(v, "categories"));
    row("加载器", list(v, "loaders"));
    row("版本", list(v, "game_versions"));
    row("客户端", s(v, "client_side"));
    row("服务端", s(v, "server_side"));
    row("更新", day(v, "updated"));
    row(
        "网址",
        format!(
            "https://modrinth.com/{}/{}",
            s(v, "project_type"),
            s(v, "slug")
        ),
    );
}

pub fn versions(v: &Value) {
    let Some(items) = v.as_array() else { return };
    if items.is_empty() {
        println!("没有符合条件的版本");
    }
    for ver in items {
        println!(
            "{}  {}  {}  [{}]  {}  {}  {}",
            s(ver, "version_number"),
            s(ver, "name"),
            s(ver, "version_type"),
            list(ver, "loaders"),
            list(ver, "game_versions"),
            day(ver, "date_published"),
            s(ver, "id")
        );
    }
}

pub fn version(v: &Value) {
    println!("{}", s(v, "name"));
    row("版本号", s(v, "version_number"));
    row("ID", s(v, "id"));
    row("项目", s(v, "project_id"));
    row("类型", s(v, "version_type"));
    row("状态", s(v, "status"));
    row("加载器", list(v, "loaders"));
    row("游戏版本", list(v, "game_versions"));
    row("发布", day(v, "date_published"));
    row("下载", n(v, "downloads").to_string());
    for f in v["files"].as_array().into_iter().flatten() {
        let primary = if f["primary"].as_bool() == Some(true) {
            "（主文件）"
        } else {
            ""
        };
        println!(
            "文件    {}  {} KB{}\n        {}",
            s(f, "filename"),
            n(f, "size") / 1024,
            primary,
            s(f, "url")
        );
    }
    if let Some(c) = v["changelog"].as_str().filter(|c| !c.is_empty()) {
        println!("\n更新日志\n{c}");
    }
}

pub fn user(v: &Value) {
    println!("{}", s(v, "username"));
    row("ID", s(v, "id"));
    row("名称", s(v, "name"));
    row("角色", s(v, "role"));
    row("简介", s(v, "bio"));
    row("注册", day(v, "created"));
}

/// 标签列表：字符串逐行输出，对象取常见字段
pub fn tags(v: &Value) {
    for item in v.as_array().into_iter().flatten() {
        match item {
            Value::String(t) => println!("{t}"),
            Value::Object(o) => {
                let parts: Vec<&str> = ["name", "version", "short", "project_type", "version_type"]
                    .iter()
                    .filter_map(|k| o.get(*k).and_then(Value::as_str))
                    .collect();
                println!("{}", parts.join("  "));
            }
            other => println!("{other}"),
        }
    }
}
