mod client;
mod cmd;
mod ctx;
mod fmt;
mod util;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

use cmd::{inbox, misc, project, search, team, user, version};

const DEFAULT_API: &str = "https://api.modrinth.com/v2";

/// Modrinth 命令行工具
///
/// 需要登录的操作请通过环境变量 MODRINTH_TOKEN 或 --token 提供个人访问令牌，
/// 令牌可在 https://modrinth.com/settings/pats 创建。
#[derive(Parser)]
#[command(name = "modrinth", version)]
struct Cli {
    /// 个人访问令牌
    #[arg(long, global = true, env = "MODRINTH_TOKEN", hide_env_values = true)]
    token: Option<String>,
    /// 接口地址，测试环境为 https://staging-api.modrinth.com/v2
    #[arg(long, global = true, env = "MODRINTH_API_URL", default_value = DEFAULT_API)]
    api_url: String,
    /// 输出原始 JSON
    #[arg(long, global = true)]
    json: bool,
    /// 跳过危险操作的确认
    #[arg(short, long, global = true)]
    yes: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 搜索项目
    Search(search::SearchArgs),
    /// 项目
    #[command(subcommand)]
    Project(project::Cmd),
    /// 版本与文件
    #[command(subcommand)]
    Version(version::Cmd),
    /// 用户
    #[command(subcommand)]
    User(user::Cmd),
    /// 团队成员
    #[command(subcommand)]
    Team(team::Cmd),
    /// 通知
    #[command(subcommand)]
    Notification(inbox::Notification),
    /// 对话
    #[command(subcommand)]
    Thread(inbox::Thread),
    /// 举报
    #[command(subcommand)]
    Report(inbox::Report),
    /// 查询分类、加载器、游戏版本等标签
    Tag {
        kind: misc::TagKind,
        /// 游戏版本只显示正式版
        #[arg(long)]
        release_only: bool,
    },
    /// 站点统计
    Statistics,
    /// 直接调用任意接口
    Api(misc::ApiArgs),
    /// 生成命令行补全脚本
    Completions { shell: Shell },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("错误：{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    if let Command::Completions { shell } = &cli.command {
        clap_complete::generate(*shell, &mut Cli::command(), "modrinth", &mut std::io::stdout());
        return Ok(());
    }
    let ctx = ctx::Ctx {
        client: client::Client::new(&cli.api_url, cli.token)?,
        json: cli.json,
        yes: cli.yes,
    };
    match cli.command {
        Command::Search(a) => search::run(&ctx, a),
        Command::Project(c) => project::run(&ctx, c),
        Command::Version(c) => version::run(&ctx, c),
        Command::User(c) => user::run(&ctx, c),
        Command::Team(c) => team::run(&ctx, c),
        Command::Notification(c) => inbox::notification(&ctx, c),
        Command::Thread(c) => inbox::thread(&ctx, c),
        Command::Report(c) => inbox::report(&ctx, c),
        Command::Tag { kind, release_only } => misc::tag(&ctx, kind, release_only),
        Command::Statistics => misc::statistics(&ctx),
        Command::Api(a) => misc::api(&ctx, a),
        Command::Completions { .. } => unreachable!(),
    }
}
