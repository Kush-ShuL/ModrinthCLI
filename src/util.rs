use anyhow::{Context, Result, anyhow, bail};
use reqwest::Method;
use reqwest::blocking::multipart::Part;
use serde_json::{Value, json};
use sha2::{Digest, Sha512};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::client::Query;
use crate::ctx::Ctx;

/// 解析 JSON 参数：直接给 JSON、`@文件路径`，或 `-` 读取标准输入
pub fn json_arg(s: &str) -> Result<Value> {
    let raw = if let Some(path) = s.strip_prefix('@') {
        fs::read_to_string(path).with_context(|| format!("无法读取 {path}"))?
    } else if s == "-" {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        buf
    } else {
        s.to_string()
    };
    serde_json::from_str(&raw).context("JSON 格式不正确")
}

/// 把 --data 里的字段合并进 base（同名字段以 --data 为准）
pub fn merge(base: &mut Value, data: &Option<String>) -> Result<()> {
    if let Some(s) = data {
        let extra = json_arg(s)?;
        let (Some(dst), Some(src)) = (base.as_object_mut(), extra.as_object()) else {
            bail!("--data 必须是 JSON 对象");
        };
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    Ok(())
}

/// 读取文本参数：直接给文本或从文件读取
pub fn text(inline: &Option<String>, file: &Option<PathBuf>) -> Result<Option<String>> {
    match (inline, file) {
        (_, Some(p)) => Ok(Some(
            fs::read_to_string(p).with_context(|| format!("无法读取 {}", p.display()))?,
        )),
        (Some(s), None) => Ok(Some(s.clone())),
        _ => Ok(None),
    }
}

/// 有值才写入对象
pub fn put<T: Into<Value>>(obj: &mut Value, key: &str, value: Option<T>) {
    if let Some(v) = value {
        obj[key] = v.into();
    }
}

/// 列表非空才写入对象
pub fn put_list(obj: &mut Value, key: &str, items: &[String]) {
    if !items.is_empty() {
        obj[key] = json!(items);
    }
}

pub fn read_file(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("无法读取 {}", path.display()))
}

pub fn file_name(path: &Path) -> Result<String> {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(String::from)
        .ok_or_else(|| anyhow!("文件名无效：{}", path.display()))
}

pub fn extension(path: &Path) -> Result<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .ok_or_else(|| anyhow!("文件缺少扩展名：{}", path.display()))
}

pub fn mime_of(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "jar" => "application/java-archive",
        "zip" | "mrpack" => "application/zip",
        _ => "application/octet-stream",
    }
}

pub fn file_part(path: &Path) -> Result<Part> {
    let name = file_name(path)?;
    let mime = mime_of(&extension(path).unwrap_or_default());
    Ok(Part::bytes(read_file(path)?)
        .file_name(name)
        .mime_str(mime)?)
}

pub fn json_part(value: &Value) -> Result<Part> {
    Ok(Part::text(value.to_string()).mime_str("application/json")?)
}

pub fn sha512_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("无法读取 {}", path.display()))?;
    let mut hasher = Sha512::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// 上传图片（图标、画廊等）
pub fn upload_image(
    ctx: &Ctx,
    method: Method,
    path: &str,
    query: Query,
    file: &Path,
) -> Result<Value> {
    let ext = extension(file)?;
    ctx.client.bytes(
        method,
        path,
        query.with("ext", &ext),
        read_file(file)?,
        mime_of(&ext),
    )
}

/// 逗号分隔、可重复的 ID 列表
pub fn ids_query(ids: &[String]) -> Query {
    Query::new().list("ids", ids)
}
