//! `LAAB mcp`: what an AI app runs to reach LAAB. It pipes stdin and stdout
//! to the socket the running app listens on (`mcp.rs`), opening LAAB in the
//! background first if it isn't running.

use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream as Stream;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Windows: the named pipe opened as a file; both ends share one handle.
#[cfg(windows)]
type Stream = std::fs::File;

const WAIT: Duration = Duration::from_secs(30);

pub fn run(args: &[String]) -> i32 {
    let demo = args.iter().any(|a| a == "--demo") || std::env::var_os("LAAB_DEMO").is_some();
    let socket = match crate::paths::Paths::root_for(demo) {
        Ok(root) => crate::paths::mcp_socket(&root),
        Err(e) => {
            eprintln!("LAAB: {e}");
            return 1;
        }
    };
    let mut input = BufReader::new(std::io::stdin());
    // Connect on the first message, so an error can answer it.
    let mut first = String::new();
    match input.read_line(&mut first) {
        Ok(0) | Err(_) => return 0,
        Ok(_) => {}
    }
    let stream = match connect(&socket) {
        Ok(s) => s,
        Err(message) => {
            eprintln!("LAAB: {message}");
            let id = serde_json::from_str::<serde_json::Value>(&first)
                .ok()
                .and_then(|v| v.get("id").cloned())
                .unwrap_or(serde_json::Value::Null);
            let reply = serde_json::json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": message}});
            let mut out = std::io::stdout();
            let _ = writeln!(out, "{reply}");
            let _ = out.flush();
            return 1;
        }
    };
    #[cfg(windows)]
    return pump(stream, first, input);
    #[cfg(unix)]
    {
        let mut to_app = match stream.try_clone() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("LAAB: {e}");
                return 1;
            }
        };
        std::thread::spawn(move || {
            if to_app.write_all(first.as_bytes()).is_ok() {
                let _ = std::io::copy(&mut input, &mut to_app);
            }
            let _ = to_app.shutdown(std::net::Shutdown::Write);
        });
        let mut from_app = stream;
        let mut out = std::io::stdout();
        let _ = std::io::copy(&mut from_app, &mut out);
        let _ = out.flush();
        0
    }
}

/// Windows: a synchronous pipe handle serialises reads and writes, so a
/// pending read would block every request. Pump it with tokio instead.
#[cfg(windows)]
fn pump(stream: Stream, first: String, mut input: BufReader<std::io::Stdin>) -> i32 {
    use std::os::windows::io::IntoRawHandle;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::windows::named_pipe::NamedPipeClient;

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let _ = tx.send(first);
    std::thread::spawn(move || {
        let mut line = String::new();
        while matches!(input.read_line(&mut line), Ok(n) if n > 0) {
            if tx.send(std::mem::take(&mut line)).is_err() {
                break;
            }
        }
    });
    let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return 1 };
    rt.block_on(async move {
        // SAFETY: an owned pipe handle opened with FILE_FLAG_OVERLAPPED.
        let pipe = match unsafe { NamedPipeClient::from_raw_handle(stream.into_raw_handle()) } {
            Ok(p) => p,
            Err(e) => {
                eprintln!("LAAB: {e}");
                return 1;
            }
        };
        let (mut read, mut write) = tokio::io::split(pipe);
        let to_app = async move {
            while let Some(line) = rx.recv().await {
                if write.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        };
        let from_app = async move {
            let mut out = std::io::stdout();
            let mut buf = vec![0u8; 64 * 1024];
            while let Ok(n) = read.read(&mut buf).await {
                if n == 0 || out.write_all(&buf[..n]).and_then(|_| out.flush()).is_err() {
                    break;
                }
            }
        };
        // ponytail: no half-close on a pipe, so after stdin ends give
        // in-flight replies 2 s; a long tool call past that is cut off.
        let to_app = async move {
            to_app.await;
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        };
        tokio::select! { _ = to_app => {}, _ = from_app => {} }
        0
    })
}

fn open(socket: &Path) -> std::io::Result<Stream> {
    #[cfg(unix)]
    return Stream::connect(socket);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_OVERLAPPED)
            .open(socket)
    }
}

fn connect(socket: &Path) -> Result<Stream, String> {
    if let Ok(s) = open(socket) {
        return Ok(s);
    }
    if launch() {
        let start = Instant::now();
        while start.elapsed() < WAIT {
            std::thread::sleep(Duration::from_millis(300));
            if let Ok(s) = open(socket) {
                return Ok(s);
            }
        }
    }
    Err("เชื่อมต่อ LAAB ไม่ได้: เปิด LAAB แล้วเปิด MCP ที่เมนู ⋯ > MCP (Can't reach LAAB: open it and turn on MCP in ⋯ > MCP.)".into())
}

#[cfg(unix)]
fn launch() -> bool {
    bundle().is_some_and(|app| {
        std::process::Command::new("/usr/bin/open")
            .arg("-g")
            .arg(&app)
            .status()
            .is_ok_and(|s| s.success())
    })
}

/// Windows: this bridge is `laab.exe` itself; start it as the app.
#[cfg(windows)]
fn launch() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut cmd = std::process::Command::new(exe);
    if std::env::args().any(|a| a == "--demo") {
        cmd.arg("--demo");
    }
    cmd.spawn().is_ok()
}

/// `…/LAAB.app` when running from inside an app bundle.
#[cfg(unix)]
fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.ends_with("Contents/MacOS") && app.extension().is_some_and(|e| e == "app")).then(|| app.to_path_buf())
}
