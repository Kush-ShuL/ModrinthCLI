---
name: modrinth-cli
description: 使用 modrinth 命令行搜索、下载、发布和管理 Modrinth 上的项目、版本、用户、团队、收藏夹等。需要操作 Modrinth 时使用。
---

# modrinth 命令行使用方法

## 登录

需要登录的操作（创建/修改/删除、通知、收藏夹、查看自己的信息等）需要个人访问令牌，
在 https://modrinth.com/settings/pats 创建。

```sh
export MODRINTH_TOKEN=mrp_xxx          # 推荐
modrinth --token mrp_xxx user me       # 或每次传参
```

- `MODRINTH_API_URL` / `--api-url`：切换接口地址，测试环境为 `https://staging-api.modrinth.com/v2`
- `--json`：输出原始 JSON，便于脚本处理
- `-y, --yes`：跳过删除等危险操作的确认
- 任何命令加 `--help` 查看详细参数

## 常用操作

```sh
# 搜索（分类/加载器/版本可重复或用逗号分隔）
modrinth search sodium -t mod -l fabric -g 1.21.1 --index downloads --limit 5

# 查看项目、版本
modrinth project get sodium
modrinth version list sodium -l fabric -g 1.21.1
modrinth version get 1.0.0 --project sodium

# 下载最新匹配版本（自动校验 sha512）
modrinth project download sodium -l fabric -g 1.21.1 -d ./mods
modrinth version download <版本ID> --all

# 用本地文件反查版本 / 检查更新
modrinth version lookup ./sodium.jar
modrinth version update ./sodium.jar -g 1.21.4

# 发布新版本（第一个文件为主文件；依赖格式 类型:项目[:版本]）
modrinth version create --project my-mod --number 1.2.0 \
  -g 1.21.1,1.21.4 -l fabric --type release \
  --changelog-file CHANGELOG.md -d required:P7dR8mSH ./build/my-mod-1.2.0.jar

# 创建 / 修改项目
modrinth project create --slug my-mod --title "My Mod" --summary "一句话简介" \
  --body-file README.md --categories utility --client-side required \
  --server-side optional --license-id MIT --icon icon.png
modrinth project edit my-mod --source-url https://github.com/me/my-mod
modrinth project icon-set my-mod icon.png
modrinth project gallery-add my-mod shot.png --featured --title "截图"
```

## 其他命令

| 命令 | 作用 |
| --- | --- |
| `user` | me、get、projects、follows、notifications、payouts、edit、icon-set 等 |
| `team` | 查看、邀请、修改、移除成员，转让所有权，接受邀请 |
| `notification` | 查看、已读、删除通知 |
| `thread` | 查看对话、发送消息 |
| `report` | 提交、查看、修改举报 |
| `tag` | categories、loaders、game-versions、licenses 等可选值 |
| `statistics` | 站点统计 |
| `completions <shell>` | 生成 bash、zsh、fish 等补全脚本 |

## 万能接口

没有对应子命令的接口可直接调用：

```sh
# 官方文档未收录的接口（如收藏夹、组织）也可以这样调用
modrinth api GET /collection/xxx
modrinth api GET /project/sodium/version -q 'loaders=["fabric"]'
modrinth api PATCH /project/my-mod -d '{"issues_url": null}'
modrinth api POST /thread/xxx -d @body.json
```

## 提示

- 修改类命令的 `--data` 可传 JSON 或 `@文件`，用来设置没有专门参数的字段（也可以把字段设为 null）。
- 项目、用户等 ID 参数都接受 ID 或标识（slug / 用户名）。
- 列表参数既可重复传入，也可用逗号分隔。
- 触发限流（每分钟 300 次）时会自动等待重试。
