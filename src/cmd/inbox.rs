//! 通知、对话、举报

use anyhow::Result;
use clap::Subcommand;
use reqwest::Method;
use serde_json::json;

use crate::client::Query;
use crate::ctx::Ctx;
use crate::util::{ids_query, put};

#[derive(Subcommand)]
pub enum Notification {
    /// 查看通知
    Get {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 标记为已读
    Read {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 删除通知
    Delete {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum Thread {
    /// 查看对话
    Get { id: String },
    /// 批量查看对话
    List {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 发送消息
    Send { id: String, text: String },
    /// 删除消息
    DeleteMessage { message_id: String },
}

#[derive(Subcommand)]
pub enum Report {
    /// 提交举报
    Create {
        /// 举报类型，见 `modrinth tag report-types`
        #[arg(long = "type")]
        report_type: String,
        /// 被举报对象的 ID
        #[arg(long)]
        item_id: String,
        /// project、user 或 version
        #[arg(long)]
        item_type: String,
        #[arg(long)]
        body: String,
    },
    /// 我提交的举报
    List {
        #[arg(long, default_value_t = 100)]
        count: u32,
    },
    /// 查看举报
    Get { id: String },
    /// 批量查看举报
    Bulk {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 修改举报
    Edit {
        id: String,
        #[arg(long)]
        body: Option<String>,
        #[arg(long)]
        closed: Option<bool>,
    },
}

pub fn notification(ctx: &Ctx, cmd: Notification) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Notification::Get { ids } => ctx.dump(&c.get("notifications", ids_query(&ids))?),
        Notification::Read { ids } => {
            ctx.dump(&c.json(Method::PATCH, "notifications", ids_query(&ids), None)?)
        }
        Notification::Delete { ids } => {
            ctx.dump(&c.json(Method::DELETE, "notifications", ids_query(&ids), None)?)
        }
    }
    Ok(())
}

pub fn thread(ctx: &Ctx, cmd: Thread) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Thread::Get { id } => ctx.dump(&c.get(&format!("thread/{id}"), Query::new())?),
        Thread::List { ids } => ctx.dump(&c.get("threads", ids_query(&ids))?),
        Thread::Send { id, text } => ctx.dump(&c.json(
            Method::POST,
            &format!("thread/{id}"),
            Query::new(),
            Some(&json!({"body": {"type": "text", "body": text}})),
        )?),
        Thread::DeleteMessage { message_id } => {
            ctx.confirm(&format!("将删除消息 {message_id}"))?;
            ctx.dump(&c.json(
                Method::DELETE,
                &format!("message/{message_id}"),
                Query::new(),
                None,
            )?)
        }
    }
    Ok(())
}

pub fn report(ctx: &Ctx, cmd: Report) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Report::Create {
            report_type,
            item_id,
            item_type,
            body,
        } => ctx.dump(&c.json(
            Method::POST,
            "report",
            Query::new(),
            Some(&json!({
                "report_type": report_type,
                "item_id": item_id,
                "item_type": item_type,
                "body": body,
            })),
        )?),
        Report::List { count } => ctx.dump(&c.get("report", Query::new().with("count", count))?),
        Report::Get { id } => ctx.dump(&c.get(&format!("report/{id}"), Query::new())?),
        Report::Bulk { ids } => ctx.dump(&c.get("reports", ids_query(&ids))?),
        Report::Edit { id, body, closed } => {
            let mut o = json!({});
            put(&mut o, "body", body);
            put(&mut o, "closed", closed);
            ctx.dump(&c.json(
                Method::PATCH,
                &format!("report/{id}"),
                Query::new(),
                Some(&o),
            )?)
        }
    }
    Ok(())
}
