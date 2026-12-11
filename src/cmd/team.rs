use anyhow::Result;
use clap::Subcommand;
use reqwest::Method;
use serde_json::json;

use crate::client::Query;
use crate::ctx::Ctx;
use crate::util::{self, ids_query, put};

#[derive(Subcommand)]
pub enum Cmd {
    /// 查看团队成员
    Members { team: String },
    /// 批量查看多个团队
    List {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 邀请成员
    Add {
        team: String,
        /// 用户 ID 或用户名
        user: String,
        #[arg(long)]
        role: Option<String>,
        /// 权限位（数字）
        #[arg(long)]
        permissions: Option<u32>,
        /// 收益分成（数字）
        #[arg(long)]
        payouts_split: Option<f64>,
        #[arg(long)]
        ordering: Option<i32>,
    },
    /// 修改成员
    Edit {
        team: String,
        user: String,
        #[arg(long)]
        role: Option<String>,
        #[arg(long)]
        permissions: Option<u32>,
        #[arg(long)]
        payouts_split: Option<f64>,
        #[arg(long)]
        ordering: Option<i32>,
        #[arg(long)]
        data: Option<String>,
    },
    /// 移除成员
    Remove { team: String, user: String },
    /// 转让所有权
    Transfer { team: String, user: String },
    /// 接受团队邀请
    Join { team: String },
}

pub fn run(ctx: &Ctx, cmd: Cmd) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Cmd::Members { team } => ctx.dump(&c.get(&format!("team/{team}/members"), Query::new())?),
        Cmd::List { ids } => ctx.dump(&c.get("teams", ids_query(&ids))?),
        Cmd::Add {
            team,
            user,
            role,
            permissions,
            payouts_split,
            ordering,
        } => {
            let mut o = json!({"user_id": user});
            put(&mut o, "role", role);
            put(&mut o, "permissions", permissions);
            put(&mut o, "payouts_split", payouts_split);
            put(&mut o, "ordering", ordering);
            ctx.dump(&c.json(
                Method::POST,
                &format!("team/{team}/members"),
                Query::new(),
                Some(&o),
            )?)
        }
        Cmd::Edit {
            team,
            user,
            role,
            permissions,
            payouts_split,
            ordering,
            data,
        } => {
            let mut o = json!({});
            put(&mut o, "role", role);
            put(&mut o, "permissions", permissions);
            put(&mut o, "payouts_split", payouts_split);
            put(&mut o, "ordering", ordering);
            util::merge(&mut o, &data)?;
            ctx.dump(&c.json(
                Method::PATCH,
                &format!("team/{team}/members/{user}"),
                Query::new(),
                Some(&o),
            )?)
        }
        Cmd::Remove { team, user } => {
            ctx.confirm(&format!("将移除成员 {user}"))?;
            ctx.dump(&c.json(
                Method::DELETE,
                &format!("team/{team}/members/{user}"),
                Query::new(),
                None,
            )?)
        }
        Cmd::Transfer { team, user } => {
            ctx.confirm(&format!("将把所有权转让给 {user}"))?;
            ctx.dump(&c.json(
                Method::PATCH,
                &format!("team/{team}/owner"),
                Query::new(),
                Some(&json!({"user_id": user})),
            )?)
        }
        Cmd::Join { team } => ctx.dump(&c.json(
            Method::POST,
            &format!("team/{team}/join"),
            Query::new(),
            None,
        )?),
    }
    Ok(())
}
