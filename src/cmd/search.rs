use anyhow::Result;
use clap::Args;
use serde_json::json;

use crate::client::Query;
use crate::ctx::Ctx;
use crate::fmt;

#[derive(Args)]
pub struct SearchArgs {
    /// 搜索关键词
    query: Option<String>,
    /// 项目类型：mod、modpack、resourcepack、shader、plugin、datapack
    #[arg(short = 't', long)]
    project_type: Option<String>,
    /// 分类，可重复或用逗号分隔，多个分类需同时满足
    #[arg(short, long, value_delimiter = ',')]
    category: Vec<String>,
    /// 加载器，多个时满足其一即可
    #[arg(short, long, value_delimiter = ',')]
    loader: Vec<String>,
    /// 游戏版本，多个时满足其一即可
    #[arg(short, long = "game-version", value_delimiter = ',')]
    game_version: Vec<String>,
    /// 客户端支持：required、optional、unsupported
    #[arg(long)]
    client_side: Option<String>,
    /// 服务端支持：required、optional、unsupported
    #[arg(long)]
    server_side: Option<String>,
    /// 许可证 ID，例如 mit
    #[arg(long)]
    license: Option<String>,
    /// 自定义筛选，如 "open_source:true"；同一个参数内用逗号表示"或"
    #[arg(long)]
    facet: Vec<String>,
    /// 排序：relevance、downloads、follows、newest、updated
    #[arg(long, default_value = "relevance")]
    index: String,
    #[arg(long, default_value_t = 10)]
    limit: u32,
    #[arg(long, default_value_t = 0)]
    offset: u32,
}

pub fn run(ctx: &Ctx, a: SearchArgs) -> Result<()> {
    let mut facets: Vec<Vec<String>> = Vec::new();
    if let Some(t) = &a.project_type {
        facets.push(vec![format!("project_type:{t}")]);
    }
    for c in &a.category {
        facets.push(vec![format!("categories:{c}")]);
    }
    if !a.loader.is_empty() {
        facets.push(a.loader.iter().map(|l| format!("categories:{l}")).collect());
    }
    if !a.game_version.is_empty() {
        facets.push(a.game_version.iter().map(|v| format!("versions:{v}")).collect());
    }
    if let Some(v) = &a.client_side {
        facets.push(vec![format!("client_side:{v}")]);
    }
    if let Some(v) = &a.server_side {
        facets.push(vec![format!("server_side:{v}")]);
    }
    if let Some(v) = &a.license {
        facets.push(vec![format!("license:{v}")]);
    }
    for f in &a.facet {
        facets.push(f.split(',').map(|s| s.trim().to_string()).collect());
    }

    let mut q = Query::new()
        .opt("query", a.query)
        .with("index", a.index)
        .with("limit", a.limit)
        .with("offset", a.offset);
    if !facets.is_empty() {
        q = q.with("facets", json!(facets));
    }
    let result = ctx.client.get("search", q)?;
    ctx.out(&result, fmt::search);
    Ok(())
}
