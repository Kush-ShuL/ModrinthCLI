use anyhow::Result;
use clap::Subcommand;
use reqwest::Method;
use serde_json::json;
use std::path::PathBuf;

use crate::client::Query;
use crate::ctx::Ctx;
use crate::fmt;
use crate::util::{self, ids_query, put};

#[derive(Subcommand)]
pub enum Cmd {
    /// 当前登录的用户
    Me,
    /// 查看用户（ID 或用户名）
    Get { id: String },
    /// 批量查看用户
    List {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 用户的项目，不填则为当前用户
    Projects { id: Option<String> },
    /// 用户关注的项目，不填则为当前用户
    Follows { id: Option<String> },
    /// 用户的通知，不填则为当前用户
    Notifications { id: Option<String> },
    /// 收益记录，不填则为当前用户
    Payouts { id: Option<String> },
    /// 提现，method 与金额由 Modrinth 校验
    Withdraw {
        amount: f64,
        /// 用户，不填则为当前用户
        #[arg(long)]
        id: Option<String>,
    },
    /// 修改资料，不填 id 则修改当前用户
    Edit {
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        username: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        email: Option<String>,
        #[arg(long)]
        bio: Option<String>,
        #[arg(long)]
        data: Option<String>,
    },
    /// 设置头像
    IconSet {
        file: PathBuf,
        #[arg(long)]
        id: Option<String>,
    },
    /// 删除头像
    IconDelete {
        #[arg(long)]
        id: Option<String>,
    },
    /// 删除账号
    Delete { id: String },
}

/// 未指定用户时，使用当前登录用户的 ID
pub fn resolve(ctx: &Ctx, id: Option<String>) -> Result<String> {
    match id {
        Some(id) => Ok(id),
        None => Ok(ctx.client.get("user", Query::new())?["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()),
    }
}

pub fn run(ctx: &Ctx, cmd: Cmd) -> Result<()> {
    let c = &ctx.client;
    let sub = |id: Option<String>, path: &str| -> Result<()> {
        let id = resolve(ctx, id)?;
        ctx.dump(&c.get(&format!("user/{id}/{path}"), Query::new())?);
        Ok(())
    };
    match cmd {
        Cmd::Me => ctx.out(&c.get("user", Query::new())?, fmt::user),
        Cmd::Get { id } => ctx.out(&c.get(&format!("user/{id}"), Query::new())?, fmt::user),
        Cmd::List { ids } => ctx.dump(&c.get("users", ids_query(&ids))?),
        Cmd::Projects { id } => sub(id, "projects")?,
        Cmd::Follows { id } => sub(id, "follows")?,
        Cmd::Notifications { id } => sub(id, "notifications")?,
        Cmd::Payouts { id } => sub(id, "payouts")?,
        Cmd::Withdraw { amount, id } => {
            ctx.confirm(&format!("将提现 {amount}"))?;
            let id = resolve(ctx, id)?;
            ctx.dump(&c.json(
                Method::POST,
                &format!("user/{id}/payouts"),
                Query::new().with("amount", amount),
                None,
            )?)
        }
        Cmd::Edit {
            id,
            username,
            name,
            email,
            bio,
            data,
        } => {
            let id = resolve(ctx, id)?;
            let mut o = json!({});
            put(&mut o, "username", username);
            put(&mut o, "name", name);
            put(&mut o, "email", email);
            put(&mut o, "bio", bio);
            util::merge(&mut o, &data)?;
            ctx.dump(&c.json(Method::PATCH, &format!("user/{id}"), Query::new(), Some(&o))?)
        }
        Cmd::IconSet { file, id } => {
            let id = resolve(ctx, id)?;
            ctx.dump(&util::upload_image(
                ctx,
                Method::PATCH,
                &format!("user/{id}/icon"),
                Query::new(),
                &file,
            )?)
        }
        Cmd::IconDelete { id } => {
            let id = resolve(ctx, id)?;
            ctx.dump(&c.json(Method::DELETE, &format!("user/{id}/icon"), Query::new(), None)?)
        }
        Cmd::Delete { id } => {
            ctx.confirm(&format!("将永久删除用户 {id}"))?;
            ctx.dump(&c.json(Method::DELETE, &format!("user/{id}"), Query::new(), None)?)
        }
    }
    Ok(())
}
