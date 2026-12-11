//! 标签、统计与原始接口调用

use anyhow::{Result, anyhow};
use clap::{Args, ValueEnum};
use reqwest::Method;

use crate::client::Query;
use crate::ctx::Ctx;
use crate::fmt;
use crate::util;

#[derive(Clone, ValueEnum)]
pub enum TagKind {
    Categories,
    Loaders,
    GameVersions,
    Licenses,
    DonationPlatforms,
    ReportTypes,
    ProjectTypes,
    SideTypes,
}

impl TagKind {
    fn path(&self) -> &'static str {
        match self {
            Self::Categories => "tag/category",
            Self::Loaders => "tag/loader",
            Self::GameVersions => "tag/game_version",
            Self::Licenses => "tag/license",
            Self::DonationPlatforms => "tag/donation_platform",
            Self::ReportTypes => "tag/report_type",
            Self::ProjectTypes => "tag/project_type",
            Self::SideTypes => "tag/side_type",
        }
    }
}

#[derive(Args)]
pub struct ApiArgs {
    /// GET、POST、PATCH、PUT、DELETE
    method: String,
    /// 接口路径，如 /project/sodium
    path: String,
    /// 查询参数 key=value，可重复
    #[arg(short, long)]
    query: Vec<String>,
    /// 请求体，JSON 或 @文件
    #[arg(short, long)]
    data: Option<String>,
}

pub fn tag(ctx: &Ctx, kind: TagKind, release_only: bool) -> Result<()> {
    let mut v = ctx.client.get(kind.path(), Query::new())?;
    if release_only {
        if let Some(a) = v.as_array_mut() {
            a.retain(|g| g["version_type"] == "release");
        }
    }
    ctx.out(&v, fmt::tags);
    Ok(())
}

pub fn statistics(ctx: &Ctx) -> Result<()> {
    ctx.dump(&ctx.client.get("statistics", Query::new())?);
    Ok(())
}

pub fn api(ctx: &Ctx, a: ApiArgs) -> Result<()> {
    let method: Method = a
        .method
        .to_uppercase()
        .parse()
        .map_err(|_| anyhow!("无效的请求方法：{}", a.method))?;
    let mut q = Query::new();
    for item in &a.query {
        let (k, v) = item
            .split_once('=')
            .ok_or_else(|| anyhow!("查询参数应为 key=value：{item}"))?;
        q = q.with(k, v);
    }
    let body = a.data.as_deref().map(util::json_arg).transpose()?;
    ctx.dump(&ctx.client.json(method, &a.path, q, body.as_ref())?);
    Ok(())
}
