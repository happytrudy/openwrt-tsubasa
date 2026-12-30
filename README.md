# OpenWrt Yamabiko 管理器

支持 x86_64 和 ARM64。使用 root 进入可信、可执行、开机时已挂载的持久目录，预留至少 60 MB 空间。需要 wget、CA 证书、tar、sha256sum 和 OpenWrt procd。路由网关模式请先安装 kmod-tun 和 ip-full。


在目标目录执行一键安装

```sh
wget -qO- https://gh-proxy.org/https://raw.githubusercontent.com/happytrudy/openwrt-tsubasa/main/install.sh | sh
```

安装器在当前目录下载并校验 tsb 和上游最新 Linux 普通版，写入 tsb、yamabiko，创建 /usr/bin/tsb 快捷入口，覆盖 /etc/init.d/yamabiko 并启用开机启动。只管理一个实例。安装后请勿移动目录。

手动上传 yamabiko.yaml 到同一目录，建议权限 600。文件名沿用 .yaml，内容必须使用上游 TOML 格式。服务通过 -config 指定绝对路径。-home 是上游初始化时的国家代码选项。缺少配置时不会启动，上传后运行 tsb 选择 2。

输入 tsb 打开菜单。1 重装并重建自启动，2 检查配置并重启，3 停止，4 显示最新版本并在输入 y 或 yes 后更新并重启，5 输出 logread -e yamabiko，6 退出。重装和更新保留配置。停止不会取消开机启动。

## 开发

安装 Rust 的 x86_64-unknown-linux-musl 和 aarch64-unknown-linux-musl 目标后运行 sh build.sh。提交 bin 目录及校验文件。在 x86_64 Linux 上用 sh test.sh 最新发布元数据.json 对应的linux-amd64.tar.gz 测试，两个参数分别为上游 GitHub releases/latest API 响应文件和对应普通版压缩包。测试模拟服务、日志和下载命令。
