# Modrinth 命令行工具

在终端里搜索、下载、发布和管理 Modrinth 上的内容。

## 安装

```sh
cargo install --path .
```

安装后命令为 `modrinth`。

## 快速开始

```sh
modrinth search sodium -l fabric -g 1.21.1
modrinth project download sodium -l fabric -g 1.21.1 -d ./mods
```

命令与参数依据[官方 API 文档](https://docs.modrinth.com/api)。

需要登录的操作（发布、修改、通知等）请先在 https://modrinth.com/settings/pats 创建令牌：

```sh
export MODRINTH_TOKEN=mrp_xxx
modrinth user me
```

也可以用 `--token` 传入。完整用法见 [skills/modrinth-cli/SKILL.md](skills/modrinth-cli/SKILL.md)，
或运行 `modrinth --help`。
