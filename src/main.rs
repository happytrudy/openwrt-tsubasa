use std::{
    fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const INIT: &str = "/etc/init.d/yamabiko";
fn home() -> Result<String> {
    Ok(std::env::current_exe()?
        .parent()
        .ok_or("目录未知")?
        .to_str()
        .ok_or("目录必须使用 UTF-8")?
        .to_owned())
}
const API: &str =
    "https://gh-proxy.org/https://api.github.com/repos/AFK-in-RL/yamabiko/releases/latest";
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
        return Ok("6".into());
    }
    Ok(s.trim().into())
}
fn restart() -> Result {
    let cfg = &format!("{}/yamabiko.yaml", home()?);
    if !Path::new(cfg).is_file() {
        return Err(format!("请手动上传 {cfg}（TOML 内容），然后选择 2").into());
    }
    run(
        &format!("{}/yamabiko", home()?),
        &["-config", cfg, "-check"],
    )?;
    run(INIT, &["restart"])?;
    println!("已请求重启，选择 5 查看日志");
    Ok(())
}
fn download(url: &str, file: &str) -> Result {
    run("wget", &["-O", file, url])
}
fn chmod(path: &str) -> Result {
    Ok(fs::set_permissions(
        path,
        fs::Permissions::from_mode(0o755),
    )?)
}
fn install(update: bool) -> Result {
    if update && !Path::new(INIT).exists() {
        return Err("请先选择 1 安装".into());
    }
    download(API, "release.json")?;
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
    println!("最新版本 {tag} ({arch})");
    if update
        && !matches!(
            ask("确认更新？[y/N] ")?.to_ascii_lowercase().as_str(),
            "y" | "yes"
        )
    {
        return Ok(());
    }
    download(
        &format!("https://gh-proxy.org/https://github.com/AFK-in-RL/yamabiko/releases/download/{tag}/{name}"),
        "pkg.tgz",
    )?;
    fs::write("checksum", format!("{hash}  pkg.tgz\n"))?;
    run("sha256sum", &["-c", "checksum"])?;
    let exe = format!("{base}/yamabiko");
    run("tar", &["-xzf", "pkg.tgz", &exe])?;
    chmod(&exe)?;
    let root = home()?;
    let cfg = &format!("{root}/yamabiko.yaml");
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
    println!("已安装 {tag}");
    if !Path::new(cfg).is_file() {
        println!("请手动上传 {cfg}（TOML 内容），然后运行 tsb 选择 2");
        return Ok(());
    }
    restart()
}
fn deploy(update: bool) -> Result {
    std::env::set_current_dir(home()?)?;
    let dir = ".tsb-work";
    fs::create_dir(dir)
        .map_err(|e| format!("无法创建 {dir}，请检查是否已有安装任务或残留目录 {e}"))?;
    let result = std::env::set_current_dir(dir)
        .map_err(Into::into)
        .and_then(|_| install(update));
    std::env::set_current_dir(home()?)?;
    fs::remove_dir_all(dir)?;
    result
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--install") {
        if let Err(e) = deploy(false) {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    loop {
        let Ok(choice) =
            ask("\nYamabiko\n1、重新安装\n2、重启\n3、停止\n4、更新\n5、日志\n6、退出\n请选择 > ")
        else {
            break;
        };
        let res = match choice.as_str() {
            "1" => deploy(false),
            "2" => restart(),
            "3" => run(INIT, &["stop"]),
            "4" => deploy(true),
            "5" => run("logread", &["-e", "yamabiko"]),
            "6" => break,
            _ => {
                println!("请输入 1 至 6");
                continue;
            }
        };
        if let Err(e) = res {
            eprintln!("{e}")
        }
    }
}
