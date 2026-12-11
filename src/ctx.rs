use anyhow::{Result, bail};
use serde_json::Value;

use crate::client::Client;
use crate::fmt;

pub struct Ctx {
    pub client: Client,
    pub json: bool,
    pub yes: bool,
}

impl Ctx {
    /// 按 --json 选择输出方式：JSON 原样输出，否则用 human 格式化
    pub fn out(&self, value: &Value, human: fn(&Value)) {
        if self.json || value.is_null() {
            self.dump(value);
        } else {
            human(value);
        }
    }

    /// 输出完整 JSON；无返回内容时提示完成
    pub fn dump(&self, value: &Value) {
        if value.is_null() && !self.json {
            println!("完成");
        } else {
            println!("{}", fmt::pretty(value));
        }
    }

    pub fn confirm(&self, what: &str) -> Result<()> {
        if self.yes {
            return Ok(());
        }
        eprint!("{what}，确认继续？[y/N] ");
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        if matches!(line.trim().to_lowercase().as_str(), "y" | "yes") {
            Ok(())
        } else {
            bail!("已取消")
        }
    }
}
