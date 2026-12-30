# OpenWrt Yamabiko 管理器

支持 x86_64 和 ARM64。使用 root 进入可信、可执行、开机时已挂载的持久目录，预留至少 60 MB 空间。需要 wget、CA 证书、tar、sha256sum 和 OpenWrt procd。路由网关模式请先安装 kmod-tun 和 ip-full。


在目标目录执行一键安装

```sh
wget -qO- https://gh-proxy.org/https://raw.githubusercontent.com/happytrudy/openwrt-tsubasa/main/install.sh | sh
```

安装器在当前目录下载并校验 tsb 和上游最新 Linux 普通版，写入 tsb、yamabiko，创建 /usr/bin/tsb 快捷入口，覆盖 /etc/init.d/yamabiko 并启用开机启动。只管理一个实例。安装后请勿移动目录。

请将 `yamabiko.toml` 手动上传到安装目录，建议将文件权限设为 `600`。服务通过 `-config` 读取该文件的绝对路径。缺少配置时不会启动，上传后运行 `tsb` 选择 `6` 启动。

从旧版升级时，请在原安装目录准备好 `yamabiko.toml`，再执行上面的一键安装命令，更新管理器并重建自启动脚本。菜单选项 `4` 只更新 Yamabiko 程序。

## 管理菜单

在任意目录运行 `tsb`。

| 选项 | 操作 |
| --- | --- |
| 1 重新安装 | 下载最新程序，保留配置，重建并启用自启动脚本 |
| 2 重启 | 检查配置后重启服务 |
| 3 停止 | 停止服务，保留开机启动设置 |
| 4 更新 | 显示最新版本，确认后更新 Yamabiko 并重启 |
| 5 日志 | 输出 `logread -e yamabiko` |
| 6 启动 | 检查配置后启动服务 |
| 7 卸载 | 确认后先禁用开机启动，再停止服务，两步成功后删除程序、服务脚本和快捷入口并退出 |
| 8 退出 | 退出管理菜单 |

更新和卸载需输入 `y` 或 `yes` 确认，直接回车取消。卸载会保留安装目录、`yamabiko.toml` 和其他用户文件。

## 开发

安装 Rust 的 x86_64-unknown-linux-musl 和 aarch64-unknown-linux-musl 目标后运行 sh build.sh。提交 bin 目录及校验文件。在 x86_64 Linux 上用 sh test.sh 最新发布元数据.json 对应的linux-amd64.tar.gz 测试，两个参数分别为上游 GitHub releases/latest API 响应文件和对应普通版压缩包。测试模拟服务、日志和下载命令。
