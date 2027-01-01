use crate::{home, Result};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

pub const SETTINGS: &str = ".tsb-proxy";

pub fn proxy(cli: Option<String>, installing: bool) -> Result<String> {
    let dir = home()?;
    let path = Path::new(&dir).join(SETTINGS);
    let value = match cli.or_else(|| std::env::var("TSB_PROXY").ok()) {
        Some(value) => value,
        None => match fs::read_to_string(&path) {
            Ok(value) => value,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        },
    };
    let value = value.trim().trim_end_matches('/');
    if !value.is_empty() {
        let rest = value
            .strip_prefix("https://")
            .or_else(|| value.strip_prefix("http://"));
        if rest.is_none_or(|s| s.is_empty() || s.starts_with('/'))
            || value.contains(['?', '#', '@'])
            || value.contains(char::is_whitespace)
        {
            return Err("请指定有效的加速站地址，例如 tsb --proxy https://gh-proxy.com".into());
        }
    }
    if installing {
        let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
        let mut file = fs::File::create_new(&tmp)?;
        writeln!(file, "{value}")?;
        fs::rename(tmp, path)?;
    }
    Ok(value.to_owned())
}

// A proxy may return an error page with HTTP 200. Validate each attempt before accepting it.
pub fn fetch<T>(
    proxy: &str,
    url: &str,
    file: &str,
    size: Option<u64>,
    validate: impl Fn() -> Result<T>,
) -> Result<T> {
    let attempt = |source: &str| {
        // Clear partial data before measuring a retry.
        fs::File::create(file)?;
        wget(source, file, size)?;
        validate()
    };
    if !proxy.is_empty() {
        match attempt(&format!("{proxy}/{url}")) {
            Ok(value) => return Ok(value),
            Err(e) => eprintln!("加速下载失败（{e}），正在直连 GitHub…"),
        }
    }
    attempt(url)
}

fn progress(percent: u64) {
    let done = (percent / 5) as usize;
    print!(
        "\r下载 Yamabiko [{}{}] {percent:3}%",
        "#".repeat(done),
        "-".repeat(20 - done)
    );
    let _ = io::stdout().flush();
}

fn wget(source: &str, file: &str, size: Option<u64>) -> Result {
    let mut child = Command::new("wget")
        .args(["-q", "-T", "20", "-O", file, source])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("无法运行 wget（{e}）"))?;
    let status = if let Some(total) = size {
        let mut last = 0;
        progress(0);
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            let bytes = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
            let percent = (bytes.saturating_mul(100) / total).min(99);
            if percent != last {
                progress(percent);
                last = percent;
            }
            std::thread::sleep(Duration::from_millis(150));
        };
        if status.success() && fs::metadata(file)?.len() == total {
            progress(100);
        }
        println!();
        status
    } else {
        child.wait()?
    };
    if !status.success() {
        return Err(format!("下载 {file} 失败（{status}）").into());
    }
    Ok(())
}
