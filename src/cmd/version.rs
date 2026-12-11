use anyhow::{Result, anyhow, bail};
use clap::{Args, Subcommand};
use reqwest::Method;
use reqwest::blocking::multipart::Form;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::client::Query;
use crate::ctx::Ctx;
use crate::fmt;
use crate::util::{self, ids_query, put, put_list};

#[derive(Args)]
pub struct CreateArgs {
    /// 所属项目的 ID 或标识
    #[arg(long)]
    project: String,
    /// 版本号
    #[arg(long)]
    number: String,
    /// 显示名称，默认与版本号相同
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    changelog: Option<String>,
    #[arg(long)]
    changelog_file: Option<PathBuf>,
    /// 支持的游戏版本
    #[arg(short, long = "game-version", required = true, value_delimiter = ',')]
    game_version: Vec<String>,
    /// 支持的加载器
    #[arg(short, long, required = true, value_delimiter = ',')]
    loader: Vec<String>,
    /// release、beta、alpha
    #[arg(long = "type", default_value = "release")]
    version_type: String,
    #[arg(long)]
    featured: bool,
    /// listed、draft、unlisted、scheduled
    #[arg(long)]
    status: Option<String>,
    /// 依赖，格式 类型:项目[:版本]，类型为 required、optional、incompatible、embedded
    #[arg(short, long)]
    dependency: Vec<String>,
    /// 其余字段，JSON 或 @文件
    #[arg(long)]
    data: Option<String>,
    /// 要上传的文件，第一个为主文件
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

#[derive(Args)]
pub struct EditArgs {
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    number: Option<String>,
    #[arg(long)]
    changelog: Option<String>,
    #[arg(long)]
    changelog_file: Option<PathBuf>,
    #[arg(short, long = "game-version", value_delimiter = ',')]
    game_version: Vec<String>,
    #[arg(short, long, value_delimiter = ',')]
    loader: Vec<String>,
    #[arg(long = "type")]
    version_type: Option<String>,
    #[arg(long)]
    featured: Option<bool>,
    #[arg(long)]
    status: Option<String>,
    /// 主文件的 sha1 或 sha512
    #[arg(long)]
    primary_file: Option<String>,
    /// 重新设置全部依赖，格式同创建
    #[arg(short, long)]
    dependency: Vec<String>,
    #[arg(long)]
    data: Option<String>,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// 列出项目的版本
    List {
        project: String,
        #[arg(short, long, value_delimiter = ',')]
        loader: Vec<String>,
        #[arg(short, long = "game-version", value_delimiter = ',')]
        game_version: Vec<String>,
        #[arg(long)]
        featured: Option<bool>,
        /// 同时返回更新日志
        #[arg(long)]
        changelog: bool,
    },
    /// 查看版本；加 --project 时 id 可以是版本号
    Get {
        id: String,
        #[arg(long)]
        project: Option<String>,
    },
    /// 批量查看版本
    Bulk {
        #[arg(required = true, value_delimiter = ',')]
        ids: Vec<String>,
    },
    /// 发布新版本
    Create(CreateArgs),
    /// 修改版本
    Edit {
        id: String,
        #[command(flatten)]
        f: EditArgs,
    },
    /// 删除版本
    Delete { id: String },
    /// 给已有版本追加文件
    AddFile {
        id: String,
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// 定时修改版本状态
    Schedule {
        id: String,
        time: String,
        status: String,
    },
    /// 下载版本文件
    Download {
        id: String,
        #[arg(short, long, default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        all: bool,
    },
    /// 通过本地文件查找它属于哪个版本
    Lookup { file: PathBuf },
    /// 检查本地文件是否有更新
    Update {
        file: PathBuf,
        /// 默认沿用当前版本的加载器
        #[arg(short, long, value_delimiter = ',')]
        loader: Vec<String>,
        /// 默认沿用当前版本的游戏版本
        #[arg(short, long = "game-version", value_delimiter = ',')]
        game_version: Vec<String>,
    },
    /// 按哈希删除版本文件
    DeleteFile {
        /// 文件的 sha512
        hash: String,
        /// 文件所在的版本 ID
        #[arg(long)]
        version_id: Option<String>,
    },
}

pub fn list(
    ctx: &Ctx,
    project: &str,
    loaders: &[String],
    game_versions: &[String],
    featured: Option<bool>,
    changelog: bool,
) -> Result<Value> {
    ctx.client.get(
        &format!("project/{project}/version"),
        Query::new()
            .list("loaders", loaders)
            .list("game_versions", game_versions)
            .opt("featured", featured)
            .with("include_changelog", changelog),
    )
}

/// 下载版本文件并校验 sha512
pub fn download(ctx: &Ctx, version: &Value, dir: &Path, all: bool) -> Result<()> {
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let chosen: Vec<&Value> = if all {
        files.iter().collect()
    } else {
        files
            .iter()
            .find(|f| f["primary"].as_bool() == Some(true))
            .or(files.first())
            .into_iter()
            .collect()
    };
    if chosen.is_empty() {
        bail!("该版本没有文件");
    }
    fs::create_dir_all(dir)?;
    for f in chosen {
        let url = f["url"].as_str().ok_or_else(|| anyhow!("文件缺少下载地址"))?;
        let name = f["filename"].as_str().unwrap_or("download");
        let dest = dir.join(name);
        eprintln!("下载 {name}");
        let hash = ctx.client.download(url, &dest)?;
        if let Some(expected) = f["hashes"]["sha512"].as_str() {
            if expected != hash {
                let _ = fs::remove_file(&dest);
                bail!("{name} 校验失败，文件已删除");
            }
        }
        println!("{}", dest.display());
    }
    Ok(())
}

fn parse_dependency(s: &str) -> Result<Value> {
    let mut parts = s.split(':');
    let kind = parts.next().unwrap_or("");
    if !["required", "optional", "incompatible", "embedded"].contains(&kind) {
        bail!("依赖格式应为 类型:项目[:版本]，收到 {s}");
    }
    let project = parts.next().filter(|p| !p.is_empty());
    let version = parts.next().filter(|p| !p.is_empty());
    if project.is_none() && version.is_none() {
        bail!("依赖 {s} 缺少项目或版本");
    }
    Ok(json!({"project_id": project, "version_id": version, "dependency_type": kind}))
}

fn parse_dependencies(items: &[String]) -> Result<Vec<Value>> {
    items.iter().map(|d| parse_dependency(d)).collect()
}

/// 读取要上传的文件，返回 (文件名, 路径)
fn upload_names(files: &[PathBuf]) -> Result<Vec<String>> {
    let names = files
        .iter()
        .map(|p| util::file_name(p))
        .collect::<Result<Vec<_>>>()?;
    for (i, n) in names.iter().enumerate() {
        if names[..i].contains(n) {
            bail!("文件名重复：{n}");
        }
    }
    Ok(names)
}

fn files_form(data: &Value, names: &[String], files: &[PathBuf]) -> Result<Form> {
    let mut form = Form::new().part("data", util::json_part(data)?);
    for (name, path) in names.iter().zip(files) {
        form = form.part(name.clone(), util::file_part(path)?);
    }
    Ok(form)
}

pub fn run(ctx: &Ctx, cmd: Cmd) -> Result<()> {
    let c = &ctx.client;
    match cmd {
        Cmd::List {
            project,
            loader,
            game_version,
            featured,
            changelog,
        } => ctx.out(
            &list(ctx, &project, &loader, &game_version, featured, changelog)?,
            fmt::versions,
        ),
        Cmd::Get { id, project } => {
            let path = match project {
                Some(p) => format!("project/{p}/version/{id}"),
                None => format!("version/{id}"),
            };
            ctx.out(&c.get(&path, Query::new())?, fmt::version);
        }
        Cmd::Bulk { ids } => ctx.out(&c.get("versions", ids_query(&ids))?, fmt::versions),
        Cmd::Create(a) => {
            let names = upload_names(&a.files)?;
            let mut data = json!({
                "project_id": a.project,
                "name": a.name.clone().unwrap_or_else(|| a.number.clone()),
                "version_number": a.number,
                "dependencies": parse_dependencies(&a.dependency)?,
                "game_versions": a.game_version,
                "version_type": a.version_type,
                "loaders": a.loader,
                "featured": a.featured,
                "file_parts": names,
                "primary_file": names[0],
            });
            put(
                &mut data,
                "changelog",
                util::text(&a.changelog, &a.changelog_file)?,
            );
            put(&mut data, "status", a.status.clone());
            util::merge(&mut data, &a.data)?;
            let result = c.multipart(Method::POST, "version", Query::new(), || {
                files_form(&data, &names, &a.files)
            })?;
            ctx.out(&result, fmt::version);
        }
        Cmd::Edit { id, f } => {
            let mut o = json!({});
            put(&mut o, "name", f.name.clone());
            put(&mut o, "version_number", f.number.clone());
            put(
                &mut o,
                "changelog",
                util::text(&f.changelog, &f.changelog_file)?,
            );
            put_list(&mut o, "game_versions", &f.game_version);
            put_list(&mut o, "loaders", &f.loader);
            put(&mut o, "version_type", f.version_type.clone());
            put(&mut o, "featured", f.featured);
            put(&mut o, "status", f.status.clone());
            put(&mut o, "primary_file", f.primary_file.as_ref().map(|h| json!(["sha512", h])));
            if !f.dependency.is_empty() {
                o["dependencies"] = json!(parse_dependencies(&f.dependency)?);
            }
            util::merge(&mut o, &f.data)?;
            ctx.dump(&c.json(Method::PATCH, &format!("version/{id}"), Query::new(), Some(&o))?)
        }
        Cmd::Delete { id } => {
            ctx.confirm(&format!("将永久删除版本 {id}"))?;
            ctx.dump(&c.json(Method::DELETE, &format!("version/{id}"), Query::new(), None)?)
        }
        Cmd::AddFile { id, files } => {
            let names = upload_names(&files)?;
            let data = json!({"file_parts": names});
            ctx.dump(&c.multipart(
                Method::POST,
                &format!("version/{id}/file"),
                Query::new(),
                || files_form(&data, &names, &files),
            )?)
        }
        Cmd::Schedule { id, time, status } => ctx.dump(&c.json(
            Method::POST,
            &format!("version/{id}/schedule"),
            Query::new(),
            Some(&json!({"time": time, "requested_status": status})),
        )?),
        Cmd::Download { id, dir, all } => {
            let ver = c.get(&format!("version/{id}"), Query::new())?;
            download(ctx, &ver, &dir, all)?;
        }
        Cmd::Lookup { file } => {
            let hash = util::sha512_file(&file)?;
            let result = c.get(
                &format!("version_file/{hash}"),
                Query::new().with("algorithm", "sha512"),
            )?;
            ctx.out(&result, fmt::version);
        }
        Cmd::Update {
            file,
            loader,
            game_version,
        } => {
            let hash = util::sha512_file(&file)?;
            let current = c.get(
                &format!("version_file/{hash}"),
                Query::new().with("algorithm", "sha512"),
            )?;
            let pick = |given: Vec<String>, key: &str| -> Vec<String> {
                if given.is_empty() {
                    current[key]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                } else {
                    given
                }
            };
            let body = json!({
                "loaders": pick(loader, "loaders"),
                "game_versions": pick(game_version, "game_versions"),
            });
            let latest = c.json(
                Method::POST,
                &format!("version_file/{hash}/update"),
                Query::new().with("algorithm", "sha512"),
                Some(&body),
            )?;
            if !ctx.json && latest["id"] == current["id"] {
                println!("已是最新版本 {}", latest["version_number"].as_str().unwrap_or(""));
            } else {
                ctx.out(&latest, fmt::version);
            }
        }
        Cmd::DeleteFile { hash, version_id } => {
            ctx.confirm(&format!("将删除文件 {hash}"))?;
            ctx.dump(&c.json(
                Method::DELETE,
                &format!("version_file/{hash}"),
                Query::new()
                    .with("algorithm", "sha512")
                    .opt("version_id", version_id),
                None,
            )?)
        }
    }
    Ok(())
}
