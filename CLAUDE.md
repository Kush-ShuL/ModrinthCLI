# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 命令

- 构建：`cargo build`（发布版 `cargo build --release`，已开 LTO 与 strip）
- 运行：`cargo run -- <子命令>`，二进制名为 `modrinth`（不是包名 `modrinth-cli`）
- 目前没有测试和 lint 配置；验证方式是直接对真实 API 跑只读命令（如 `search`、`project get sodium`、`version list`）。需要登录的接口用 `MODRINTH_TOKEN`，测试环境用 `MODRINTH_API_URL=https://staging-api.modrinth.com/v2`。

## API 依据

所有端点、参数、请求体以官方 OpenAPI 为准：[openapi.yaml](https://docs.modrinth.com/openapi.yaml)（v2.7.0）。文档里没有的端点（收藏夹、组织、`thread read`、`report --all` 等）故意不做成子命令，需要时用 `modrinth api` 直接调用。新增或修改命令前先对照该文件。

## 架构

同步阻塞的 clap derive CLI，所有命令共用一个 `Ctx`（`src/ctx.rs`：`Client` + `--json` + `--yes`）。

- `src/main.rs`：全局参数（`--token`/`MODRINTH_TOKEN`、`--api-url`/`MODRINTH_API_URL`、`--json`、`-y`）和顶层分发；每个子命令模块暴露 `Cmd` 枚举与 `run`。
- `src/client.rs`：唯一的 HTTP 出口。负责 `Authorization` 头（令牌原样放入，不加 `Bearer`）、429 按 `x-ratelimit-reset` 重试、错误体解析、`download`（流式写入并计算 sha512）。查询参数用 `Query` 构造器；Modrinth 的数组参数是 JSON 字符串（`ids=["a","b"]`），由 `Query::list` 生成。multipart 与 bytes 请求以闭包/克隆方式构造，保证重试可重放。
- `src/ctx.rs`：输出统一走 `ctx.out(value, 格式化函数)`（有人类可读格式的命令）或 `ctx.dump(value)`（直接 JSON）；`--json` 时一律输出原始 JSON。危险操作先调用 `ctx.confirm`。
- `src/fmt.rs`：仅有搜索、项目、版本、用户、标签的人类可读格式，其余命令输出 JSON。
- `src/util.rs`：`--data` 的 JSON/`@文件`/`-` 解析与合并、`put`/`put_list`（只写入有值的字段）、文件与图片上传、sha512。
- `src/cmd/`：`search`、`project`、`version`、`user`、`team`、`inbox`（通知/对话/举报）、`misc`（标签、统计、`api` 万能调用）。

## 约定

- 创建/编辑类命令：常用字段做成参数，其余字段通过 `--data` 合并（同名以 `--data` 为准），这样不必为每个 API 字段加参数。
- 列表参数统一用 `value_delimiter = ','`，既可重复也可逗号分隔。
- 用户未指定用户时，`user::resolve` 会请求 `GET /user` 取当前登录用户 ID。
- 命令行帮助和报错文案为中文，面向普通用户，避免技术术语。
- 使用说明维护在 `skills/modrinth-cli/SKILL.md`，README 只写安装与快速开始；改动命令时同步更新 SKILL.md。
