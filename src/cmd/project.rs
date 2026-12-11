use anyhow::Result;
use clap::{Args, Subcommand};
use reqwest::Method;
use reqwest::blocking::multipart::Form;
use serde_json::{Value, json};
use std::path::PathBuf;

use super::version;
use crate::client::Query;
use crate::ctx::Ctx;
use crate::fmt;
use crate::util::{self, ids_query, put, put_list};

/// 创建与编辑项目共用的字段
#[derive(Args)]
pub struct Fields {
    /// 项目标识（URL 中使用）
    #[arg(long)]
    slug: Option<String>,
    #[arg(long)]
    title: Option<String>,
    /// 一句话简介
    #[arg(long)]
    summary: Option<String>,
    /// 详细介绍（Markdown）
    #[arg(long)]
    body: Option<String>,
    /// 从文件读取详细介绍
    #[arg(long)]
    body_file: Option<PathBuf>,
    #[arg(long, value_delimiter = ',')]
    categories: Vec<String>,
    #[arg(long, value_delimiter = ',')]
    additional_categories: Vec<String>,
    /// required、optional、unsupported
    #[arg(long)]
    client_side: Option<String>,
    /// required、optional、unsupported
    #[arg(long)]
    server_side: Option<String>,
    /// 许可证 ID，例如 MIT
    #[arg(long)]
    license_id: Option<String>,
    #[arg(long)]
    license_url: Option<String>,
    #[arg(long)]
    status: Option<String>,
    #[arg(long)]
    requested_status: Option<String>,
    #[arg(long)]
    issues_url: Option<String>,
    #[arg(long)]
    source_url: Option<String>,
    #[arg(long)]
    wiki_url: Option<String>,
    #[arg(long)]
    discord_url: Option<String>,
    /// 其余字段，JSON 或 @文件，会覆盖上面的同名字段
    #[arg(long)]
    data: Option<String>,
}

impl Fields {
    fn build(&self) -> Result<Value> {
        let mut o = json!({});
        put(&mut o, "slug", self.slug.clone());
        put(&mut o, "title", self.title.clone());
        put(&mut o, "description", self.summary.clone());
        put(&mut o, "body", util::text(&self.body, &self.body_file)?);
        put_list(&mut o, "categories", &self.categories);
        put_list(&mut o, "additional_categories", &self.additional_categories);
        put(&mut o, "client_side", self.client_side.clone());
        put(&mut o, "server_side", self.server_side.clone());
        put(&mut o, "license_id", self.license_id.clone());
        put(&mut o, "license_url", self.license_url.clone());
        put(&mut o, "status", self.status.clone());
        put(&mut o, "requested_status", self.requested_status.clone());
        put(&mut o, "issues_url", self.issues_url.clone());
        put(&mut o, "source_url", self.source_url.clone());
        put(&mut o, "wiki_url", self.wiki_url.clone());
        put(&mut o, "discord_url", self.discord_url.clone());
        util::merge(&mut o, &self.data)?;
        Ok(o)
    }
}

#[derive(Subcommand)]
pub enum Cmd {
    /// 查看项目
    Get { id: String },
    /// 批量查看项目
    List {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 随机项目
    Random {
        #[arg(short, long, default_value_t = 5)]
        count: u32,
    },
    /// 检查标识或 ID 是否存在
    Check { id: String },
    /// 创建项目（默认保存为草稿）
    Create {
        #[command(flatten)]
        f: Fields,
        /// 项目类型：mod 或 modpack
        #[arg(long = "type", default_value = "mod")]
        project_type: String,
        /// 图标文件
        #[arg(long)]
        icon: Option<PathBuf>,
        /// 直接提交审核，不保存为草稿
        #[arg(long)]
        no_draft: bool,
    },
    /// 修改项目
    Edit {
        id: String,
        #[command(flatten)]
        f: Fields,
    },
    /// 批量修改项目，对所有项目应用同样的修改
    BulkEdit {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
        #[command(flatten)]
        f: Fields,
    },
    /// 删除项目
    Delete { id: String },
    /// 设置图标
    IconSet { id: String, file: PathBuf },
    /// 删除图标
    IconDelete { id: String },
    /// 添加画廊图片
    GalleryAdd {
        id: String,
        file: PathBuf,
        #[arg(long)]
        featured: bool,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        ordering: Option<i32>,
    },
    /// 修改画廊图片，url 为图片地址
    GalleryEdit {
        id: String,
        url: String,
        #[arg(long)]
        featured: Option<bool>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        ordering: Option<i32>,
    },
    /// 删除画廊图片，url 为图片地址
    GalleryDelete { id: String, url: String },
    /// 查看依赖
    Dependencies { id: String },
    /// 关注
    Follow { id: String },
    /// 取消关注
    Unfollow { id: String },
    /// 定时修改项目状态（时间为 ISO 8601，如 2026-12-31T00:00:00Z）
    Schedule {
        id: String,
        time: String,
        /// 到时间后的状态
        status: String,
    },
    /// 查看项目成员
    Members { id: String },
    /// 下载项目最新的匹配版本
    Download {
        id: String,
        /// 指定版本 ID 或版本号，不指定则取最新
        #[arg(long)]
        version: Option<String>,
        #[arg(short, long, value_delimiter = ',')]
        loader: Vec<String>,
        #[arg(short, long = "game-version", value_delimiter = ',')]
        game_version: Vec<String>,
        /// 保存目录
        #[arg(short, long, default_value = ".")]
        dir: PathBuf,
        /// 下载全部文件，而不仅是主文件
        #[arg(long)]
        all: bool,
    },
}

pub fn run(ctx: &Ctx, cmd: Cmd) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Cmd::Get { id } => ctx.out(&c.get(&format!("project/{id}"), Query::new())?, fmt::project),
        Cmd::List { ids } => ctx.dump(&c.get("projects", ids_query(&ids))?),
        Cmd::Random { count } => {
            ctx.dump(&c.get("projects_random", Query::new().with("count", count))?)
        }
        Cmd::Check { id } => ctx.dump(&c.get(&format!("project/{id}/check"), Query::new())?),
        Cmd::Create {
            f,
            project_type,
            icon,
            no_draft,
        } => {
            let mut data = f.build()?;
            data["project_type"] = json!(project_type);
            data["is_draft"] = json!(!no_draft);
            data["initial_versions"] = json!([]);
            if data.get("body").is_none() {
                data["body"] = json!("");
            }
            util::merge(&mut data, &f.data)?;
            let result = c.multipart(Method::POST, "project", Query::new(), || {
                let mut form = Form::new().part("data", util::json_part(&data)?);
                if let Some(icon) = &icon {
                    form = form.part("icon", util::file_part(icon)?);
                }
                Ok(form)
            })?;
            ctx.out(&result, fmt::project);
        }
        Cmd::Edit { id, f } => ctx.dump(&c.json(
            Method::PATCH,
            &format!("project/{id}"),
            Query::new(),
            Some(&f.build()?),
        )?),
        Cmd::BulkEdit { ids, f } => ctx.dump(&c.json(
            Method::PATCH,
            "projects",
            ids_query(&ids),
            Some(&f.build()?),
        )?),
        Cmd::Delete { id } => {
            ctx.confirm(&format!("将永久删除项目 {id}"))?;
            ctx.dump(&c.json(Method::DELETE, &format!("project/{id}"), Query::new(), None)?)
        }
        Cmd::IconSet { id, file } => ctx.dump(&util::upload_image(
            ctx,
            Method::PATCH,
            &format!("project/{id}/icon"),
            Query::new(),
            &file,
        )?),
        Cmd::IconDelete { id } => ctx.dump(&c.json(
            Method::DELETE,
            &format!("project/{id}/icon"),
            Query::new(),
            None,
        )?),
        Cmd::GalleryAdd {
            id,
            file,
            featured,
            title,
            description,
            ordering,
        } => ctx.dump(&util::upload_image(
            ctx,
            Method::POST,
            &format!("project/{id}/gallery"),
            Query::new()
                .with("featured", featured)
                .opt("title", title)
                .opt("description", description)
                .opt("ordering", ordering),
            &file,
        )?),
        Cmd::GalleryEdit {
            id,
            url,
            featured,
            title,
            description,
            ordering,
        } => ctx.dump(&c.json(
            Method::PATCH,
            &format!("project/{id}/gallery"),
            Query::new()
                .with("url", url)
                .opt("featured", featured)
                .opt("title", title)
                .opt("description", description)
                .opt("ordering", ordering),
            None,
        )?),
        Cmd::GalleryDelete { id, url } => ctx.dump(&c.json(
            Method::DELETE,
            &format!("project/{id}/gallery"),
            Query::new().with("url", url),
            None,
        )?),
        Cmd::Dependencies { id } => {
            ctx.dump(&c.get(&format!("project/{id}/dependencies"), Query::new())?)
        }
        Cmd::Follow { id } => ctx.dump(&c.json(
            Method::POST,
            &format!("project/{id}/follow"),
            Query::new(),
            None,
        )?),
        Cmd::Unfollow { id } => ctx.dump(&c.json(
            Method::DELETE,
            &format!("project/{id}/follow"),
            Query::new(),
            None,
        )?),
        Cmd::Schedule { id, time, status } => ctx.dump(&c.json(
            Method::POST,
            &format!("project/{id}/schedule"),
            Query::new(),
            Some(&json!({"time": time, "requested_status": status})),
        )?),
        Cmd::Members { id } => ctx.dump(&c.get(&format!("project/{id}/members"), Query::new())?),
        Cmd::Download {
            id,
            version,
            loader,
            game_version,
            dir,
            all,
        } => {
            let ver = match version {
                Some(v) => c.get(&format!("project/{id}/version/{v}"), Query::new())?,
                None => {
                    let list = version::list(ctx, &id, &loader, &game_version, None, false)?;
                    list.get(0)
                        .cloned()
                        .ok_or_else(|| anyhow::anyhow!("没有符合条件的版本"))?
                }
            };
            version::download(ctx, &ver, &dir, all)?;
        }
    }
    Ok(())
}
