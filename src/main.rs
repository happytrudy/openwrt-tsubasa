mod download;
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const INIT: &str = "/etc/init.d/yamabiko";
const ENTRY: &str = "/usr/bin/tsb";
fn home() -> Result<String> {
    Ok(std::env::current_exe()?
        .parent()
        .ok_or("目录未知")?
        .to_str()
        .ok_or("目录必须使用 UTF-8")?
        .to_owned())
}
const API: &str = "https://api.github.com/repos/AFK-in-RL/yamabiko/releases/latest";
fn run(cmd: &str, args: &[&str]) -> Result {
    let status = Command::new(cmd)
        .args(args)
        .status()
        .map_err(|e| format!("{cmd}: {e}"))?;
    if !status.success() {
        return Err(format!("{cmd} 执行失败 {status}").into());
    }
    Ok(())
}
fn ask(prompt: &str) -> Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut s = String::new();
    if io::stdin().read_line(&mut s)? == 0 {
        return Ok("8".into());
    }
    Ok(s.trim().into())
}
fn confirm(prompt: &str) -> Result<bool> {
    Ok(matches!(
        ask(prompt)?.to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}
fn start_service(action: &str) -> Result {
    let cfg = &format!("{}/yamabiko.toml", home()?);
    if !Path::new(cfg).is_file() {
        return Err(format!("请手动上传 {cfg}，然后选择 6 启动").into());
    }
    run(
        &format!("{}/yamabiko", home()?),
        &["-config", cfg, "-check"],
    )?;
    run(INIT, &[action])?;
    let label = if action == "start" {
        "启动"
    } else {
        "重启"
    };
    wait_for_service(true)?;
    println!("{label}成功");
    Ok(())
}
fn stop_service() -> Result {
    run(INIT, &["stop"])?;
    wait_for_service(false)?;
    println!("停止成功");
    Ok(())
}
fn wait_for_service(running: bool) -> Result {
    // Allow for procd's asynchronous startup and the 20-second termination timeout.
    let deadline = Instant::now() + Duration::from_secs(if running { 8 } else { 25 });
    loop {
        let status = Command::new(INIT).arg("status").output()?;
        match status.status.code() {
            Some(0) if running && status.stdout.starts_with(b"running") => return Ok(()),
            Some(3 | 5) if !running => return Ok(()),
            Some(0 | 3 | 5) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(500))
            }
            _ if running => return Err("无法确认服务已运行，请选择 5 查看日志".into()),
            _ => return Err("无法确认服务已停止".into()),
        }
    }
}
fn uninstall() -> Result<bool> {
    let root = home()?;
    let manager = Path::new(&root).join("tsb");
    let binary = Path::new(&root).join("yamabiko");
    let entry = Path::new(ENTRY);
    let root_line = format!("ROOT='{}'", root.replace("'", r"'\''"));
    if !fs::read_to_string(INIT)?
        .lines()
        .any(|line| line == root_line)
    {
        return Err("服务脚本与当前安装目录不匹配，已取消卸载".into());
    }
    println!("将禁用开机启动并停止服务，删除 {root} 中的 yamabiko、tsb 及系统服务脚本，保留配置和其他文件。");
    if !confirm("确认卸载？[y/N] ")? {
        return Ok(false);
    }
    run(INIT, &["disable"])?;
    stop_service()?;
    let settings = Path::new(&root).join(download::SETTINGS);
    if settings.is_file() {
        fs::remove_file(settings)?;
    }
    if binary.try_exists()? {
        fs::remove_file(binary)?;
    }
    if entry.is_symlink() && fs::read_link(entry)? == manager {
        fs::remove_file(entry)?;
    }
    fs::remove_file(INIT)?;
    fs::remove_file(manager)?;
    println!("已卸载，保留安装目录 {root} 和用户配置");
    Ok(true)
}
fn chmod(path: &str) -> Result {
    Ok(fs::set_permissions(
        path,
        fs::Permissions::from_mode(0o755),
    )?)
}
struct Release {
    tag: String,
    base: String,
    hash: String,
    size: u64,
}
fn read_release() -> Result<Release> {
    let r: serde_json::Value = serde_json::from_slice(&fs::read("release.json")?)?;
    let tag = r["tag_name"].as_str().ok_or("无法读取最新版本")?;
    let ver = tag.trim_start_matches('v');
    if ver.is_empty() || !ver.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err("版本格式异常".into());
    }
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return Err("不支持此架构".into()),
    };
    let base = format!("yamabiko-{ver}-linux-{arch}");
    let name = format!("{base}.tar.gz");
    let asset = r["assets"]
        .as_array()
        .ok_or("无发布文件")?
        .iter()
        .find(|a| a["name"] == name)
        .ok_or("无匹配安装包")?;
    let hash = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("缺少 SHA256")?;
    let size = asset["size"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or("缺少安装包大小")?;
    Ok(Release {
        tag: tag.to_owned(),
        base,
        hash: hash.to_owned(),
        size,
    })
}
fn install(update: bool, proxy: &str) -> Result {
    if update && !Path::new(INIT).exists() {
        return Err("请先选择 1 安装".into());
    }
    println!("正在查询最新版本…");
    let Release {
        tag,
        base,
        hash,
        size,
    } = download::fetch(proxy, API, "release.json", None, read_release)?;
    println!("最新版本 {tag} ({})", std::env::consts::ARCH);
    if update && !confirm("确认更新？[y/N] ")? {
        return Ok(());
    }
    let url =
        format!("https://github.com/AFK-in-RL/yamabiko/releases/download/{tag}/{base}.tar.gz");
    fs::write("checksum", format!("{hash}  pkg.tgz\n"))?;
    download::fetch(proxy, &url, "pkg.tgz", Some(size), || {
        if !Command::new("sha256sum")
            .args(["-c", "checksum"])
            .output()?
            .status
            .success()
        {
            return Err("安装包 SHA256 校验失败".into());
        }
        Ok(())
    })?;
    println!("下载成功，SHA256 校验通过");
    let exe = format!("{base}/yamabiko");
    run("tar", &["-xzf", "pkg.tgz", &exe])?;
    chmod(&exe)?;
    let root = home()?;
    let cfg = &format!("{root}/yamabiko.toml");
    if Path::new(cfg).is_file() {
        run(&format!("./{exe}"), &["-config", cfg, "-check"])?;
    }
    fs::rename(exe, format!("{root}/yamabiko"))?;
    if !update {
        fs::write(
            "init",
            include_str!("../yamabiko.init").replace("@ROOT@", &root.replace("'", r"'\''")),
        )?;
        chmod("init")?;
        fs::copy("init", INIT)?;
        run(INIT, &["enable"])?;
    }
    let label = if update { "更新" } else { "安装" };
    if !Path::new(cfg).is_file() {
        println!("程序{label}成功，当前版本 {tag}。缺少配置，未启动服务。请手动上传 {cfg}，然后运行 tsb 选择 6 启动");
        return Ok(());
    }
    start_service("restart")?;
    println!("{label}成功，当前版本 {tag}");
    Ok(())
}
fn deploy(update: bool, proxy: &str) -> Result {
    std::env::set_current_dir(home()?)?;
    let dir = ".tsb-work";
    fs::create_dir(dir)
        .map_err(|e| format!("无法创建 {dir}，请检查是否已有安装任务或残留目录 {e}"))?;
    let result = std::env::set_current_dir(dir)
        .map_err(Into::into)
        .and_then(|_| install(update, proxy));
    std::env::set_current_dir(home()?)?;
    fs::remove_dir_all(dir)?;
    result
}
fn main() {
    if let Err(e) = execute() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn execute() -> Result {
    let mut install = false;
    let mut cli = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--install" => install = true,
            "--proxy" => {
                cli = Some(match args.next() {
                    Some(address) => address,
                    None => ask("请输入本次加速站地址（留空直连） > ")?,
                })
            }
            _ if arg.starts_with("--proxy=") => cli = Some(arg[8..].to_owned()),
            _ => return Err("用法 tsb [--proxy https://gh-proxy.com]".into()),
        }
    }
    let proxy = download::proxy(cli, install)?;
    if install {
        return deploy(false, &proxy);
    }
    loop {
        let Ok(choice) = ask(
            "\nYamabiko\n1、重新安装\n2、重启\n3、停止\n4、更新\n5、日志\n6、启动\n7、卸载\n8、退出\n请选择 > ",
        ) else {
            break;
        };
        let res = match choice.as_str() {
            "1" => deploy(false, &proxy),
            "2" => start_service("restart"),
            "3" => stop_service(),
            "4" => deploy(true, &proxy),
            "5" => run("logread", &["-e", "yamabiko"]),
            "6" => start_service("start"),
            "7" => match uninstall() {
                Ok(true) => break,
                Ok(false) => continue,
                Err(e) => Err(e),
            },
            "8" => break,
            _ => {
                println!("请输入 1 至 8");
                continue;
            }
        };
        if let Err(e) = res {
            eprintln!("{e}")
        }
    }
    Ok(())
}
