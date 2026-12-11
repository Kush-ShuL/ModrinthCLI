use anyhow::{Context, Result, bail};
use reqwest::Method;
use reqwest::blocking::{Client as Http, RequestBuilder, Response, multipart::Form};
use serde_json::Value;
use sha2::{Digest, Sha512};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// 查询参数构造器，空值会被忽略
#[derive(Default)]
pub struct Query(Vec<(String, String)>);

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, key: &str, value: impl ToString) -> Self {
        self.0.push((key.into(), value.to_string()));
        self
    }

    pub fn opt<T: ToString>(self, key: &str, value: Option<T>) -> Self {
        match value {
            Some(v) => self.with(key, v),
            None => self,
        }
    }

    /// Modrinth 的数组参数形如 `["a","b"]`
    pub fn list(self, key: &str, items: &[String]) -> Self {
        if items.is_empty() {
            self
        } else {
            self.with(key, serde_json::to_string(items).unwrap())
        }
    }
}

pub struct Client {
    http: Http,
    base: String,
    token: Option<String>,
}

impl Client {
    pub fn new(base: &str, token: Option<String>) -> Result<Self> {
        let http = Http::builder()
            .user_agent(concat!("modrinth-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(300))
            .build()?;
        Ok(Self {
            http,
            base: base.trim_end_matches('/').to_string(),
            token: token.filter(|t| !t.trim().is_empty()),
        })
    }

    fn request(&self, method: Method, path: &str, query: &Query) -> RequestBuilder {
        let url = format!("{}/{}", self.base, path.trim_start_matches('/'));
        let mut rb = self.http.request(method, url).query(&query.0);
        if let Some(token) = &self.token {
            rb = rb.header("Authorization", token.trim());
        }
        rb
    }

    fn execute(&self, build: impl Fn() -> Result<RequestBuilder>) -> Result<Value> {
        let mut retries = 0;
        loop {
            let resp = build()?.send().context("请求失败，请检查网络")?;
            if resp.status().as_u16() == 429 && retries < 3 {
                retries += 1;
                let wait = resp
                    .headers()
                    .get("x-ratelimit-reset")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(5)
                    .clamp(1, 60);
                eprintln!("请求过于频繁，{wait} 秒后重试");
                std::thread::sleep(Duration::from_secs(wait));
                continue;
            }
            return self.parse(resp);
        }
    }

    fn parse(&self, resp: Response) -> Result<Value> {
        let status = resp.status();
        let text = resp.text()?;
        if status.is_success() {
            if text.trim().is_empty() {
                return Ok(Value::Null);
            }
            return Ok(serde_json::from_str(&text).unwrap_or(Value::String(text)));
        }
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| {
                let error = v.get("error")?.as_str()?.to_string();
                let desc = v.get("description").and_then(Value::as_str).unwrap_or("");
                Some(format!("{error} {desc}"))
            })
            .unwrap_or(text);
        let hint = if matches!(status.as_u16(), 401 | 404) && self.token.is_none() {
            "\n提示：该操作可能需要登录，请设置环境变量 MODRINTH_TOKEN 或使用 --token"
        } else {
            ""
        };
        bail!("HTTP {}：{}{}", status.as_u16(), message.trim(), hint)
    }

    pub fn get(&self, path: &str, query: Query) -> Result<Value> {
        self.json(Method::GET, path, query, None)
    }

    pub fn json(
        &self,
        method: Method,
        path: &str,
        query: Query,
        body: Option<&Value>,
    ) -> Result<Value> {
        self.execute(|| {
            let rb = self.request(method.clone(), path, &query);
            Ok(match body {
                Some(b) => rb.json(b),
                None => rb,
            })
        })
    }

    pub fn bytes(
        &self,
        method: Method,
        path: &str,
        query: Query,
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<Value> {
        self.execute(|| {
            Ok(self
                .request(method.clone(), path, &query)
                .header("Content-Type", content_type)
                .body(body.clone()))
        })
    }

    pub fn multipart(
        &self,
        method: Method,
        path: &str,
        query: Query,
        form: impl Fn() -> Result<Form>,
    ) -> Result<Value> {
        self.execute(|| Ok(self.request(method.clone(), path, &query).multipart(form()?)))
    }

    /// 下载文件到 dest，返回 sha512
    pub fn download(&self, url: &str, dest: &Path) -> Result<String> {
        let mut resp = self.http.get(url).send().context("下载失败")?;
        if !resp.status().is_success() {
            bail!("下载失败：HTTP {}", resp.status().as_u16());
        }
        let tmp = dest.with_extension("part");
        let result = (|| -> Result<String> {
            let mut writer = HashWriter {
                file: File::create(&tmp)?,
                hasher: Sha512::new(),
            };
            resp.copy_to(&mut writer)?;
            Ok(hex::encode(writer.hasher.finalize()))
        })();
        match result {
            Ok(hash) => {
                fs::rename(&tmp, dest)?;
                Ok(hash)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                Err(e)
            }
        }
    }
}

struct HashWriter {
    file: File,
    hasher: Sha512,
}

impl Write for HashWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.hasher.update(buf);
        self.file.write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
