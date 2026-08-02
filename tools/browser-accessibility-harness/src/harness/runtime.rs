impl Browser {
    fn shutdown(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        if self
            .child
            .try_wait()
            .map_err(|_| "browser.cleanup-status-failed".to_string())?
            .is_none()
        {
            self.child
                .kill()
                .map_err(|_| "browser.cleanup-kill-failed".to_string())?;
        }
        self.child
            .wait()
            .map_err(|_| "browser.cleanup-wait-failed".to_string())?;
        let deadline = Instant::now() + CLEANUP_TIMEOUT;
        loop {
            match fs::remove_dir_all(&self.profile) {
                Ok(()) => break,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Err(_) if Instant::now() < deadline => thread::sleep(POLL),
                Err(_) => return Err("browser.cleanup-profile-failed".to_string()),
            }
        }
        self.cleaned = true;
        Ok(())
    }
}

impl StaticServer {
    fn shutdown(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        self.stop.store(true, Ordering::SeqCst);
        TcpStream::connect_timeout(&self.addr, READ_TIMEOUT)
            .map_err(|_| "fixture.cleanup-wakeup-failed".to_string())?;
        if let Some(handle) = self.handle.take() {
            handle
                .join()
                .map_err(|_| "fixture.cleanup-join-failed".to_string())?;
        }
        self.cleaned = true;
        Ok(())
    }
}

fn launch_browser_session(command: &str, url: &str) -> Result<(Browser, String), String> {
    let mut last_error = "browser.startup-failed".to_string();
    for _ in 0..2 {
        let mut browser = launch_browser(command, url)?;
        match wait_for_debug_port(&mut browser)
            .and_then(|port| wait_for_page(&mut browser, port, url))
        {
            Ok(websocket_url) => return Ok((browser, websocket_url)),
            Err(error) => {
                browser.shutdown()?;
                last_error = error;
            }
        }
    }
    Err(last_error)
}

fn launch_browser(command: &str, url: &str) -> Result<Browser, String> {
    let configured_temp = env::temp_dir();
    let profile_root = if configured_temp.as_os_str().as_encoded_bytes().len() <= 64 {
        configured_temp
    } else {
        // Chromium creates Unix sockets below the profile and rejects long TMPDIR paths.
        PathBuf::from("/tmp")
    };
    let profile = profile_root.join(format!("rats-accessibility-{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    fs::create_dir_all(&profile).map_err(|_| "browser.profile-failed".to_string())?;
    let child = Command::new(command)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--remote-debugging-port=0",
            &format!("--user-data-dir={}", profile.display()),
            url,
        ])
        .env("TMPDIR", &profile_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match child {
        Ok(child) => Ok(Browser {
            child,
            profile,
            cleaned: false,
        }),
        Err(_) => {
            fs::remove_dir_all(profile)
                .map_err(|_| "browser.unavailable-cleanup-failed".to_string())?;
            Err("browser.unavailable".to_string())
        }
    }
}

fn wait_for_debug_port(browser: &mut Browser) -> Result<u16, String> {
    let deadline = Instant::now() + TIMEOUT;
    let port_file = browser.profile.join("DevToolsActivePort");
    while Instant::now() < deadline {
        if browser
            .child
            .try_wait()
            .map_err(|_| "browser.lifecycle-check-failed".to_string())?
            .is_some()
        {
            return Err("browser.exited-before-debug-ready".to_string());
        }
        if let Ok(text) = fs::read_to_string(&port_file)
            && let Some(port) = text
                .lines()
                .next()
                .and_then(|line| line.parse::<u16>().ok())
        {
            return Ok(port);
        }
        thread::sleep(POLL);
    }
    Err("browser.debug-port-timeout".to_string())
}

fn wait_for_page(browser: &mut Browser, port: u16, expected_url: &str) -> Result<String, String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if browser
            .child
            .try_wait()
            .map_err(|_| "browser.lifecycle-check-failed".to_string())?
            .is_some()
        {
            return Err("browser.exited-before-page-ready".to_string());
        }
        if let Ok(body) = http_get(port, "/json/list")
            && let Ok(targets) = serde_json::from_str::<Value>(&body)
            && let Some(url) = targets.as_array().and_then(|targets| {
                targets.iter().find_map(|target| {
                    (target["type"] == "page" && target["url"] == expected_url)
                        .then(|| {
                            target["webSocketDebuggerUrl"]
                                .as_str()
                                .map(ToString::to_string)
                        })
                        .flatten()
                })
            })
        {
            return Ok(url);
        }
        thread::sleep(POLL);
    }
    Err("browser.page-timeout".to_string())
}

fn http_get(port: u16, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .map_err(|_| "browser.debug-connect-failed".to_string())?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|_| "browser.debug-timeout".to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|_| "browser.debug-request-failed".to_string())?;
    let mut response = Vec::new();
    let mut buffer = [0_u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => response.extend_from_slice(&buffer[..count]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) && !response.is_empty() =>
            {
                break;
            }
            Err(_) => return Err("browser.debug-response-failed".to_string()),
        }
    }
    let response =
        String::from_utf8(response).map_err(|_| "browser.debug-response-invalid".to_string())?;
    response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .ok_or_else(|| "browser.debug-http-invalid".to_string())
}

fn start_server(dist: PathBuf) -> Result<StaticServer, String> {
    if !dist.join("index.html").is_file() {
        return Err("fixture.bundle-missing".to_string());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|_| "fixture.server-bind-failed".to_string())?;
    let addr = listener
        .local_addr()
        .map_err(|_| "fixture.server-address-failed".to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let handle = thread::spawn(move || serve(listener, &dist, &thread_stop));
    Ok(StaticServer {
        addr,
        stop,
        handle: Some(handle),
        cleaned: false,
    })
}

fn serve(listener: TcpListener, dist: &Path, stop: &AtomicBool) {
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(mut stream) = stream {
            let _ = serve_one(&mut stream, dist);
        }
    }
}

fn serve_one(stream: &mut TcpStream, dist: &Path) -> Result<(), String> {
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|_| "fixture.server-timeout".to_string())?;
    let mut buffer = [0_u8; 8192];
    let count = stream
        .read(&mut buffer)
        .map_err(|_| "fixture.server-read".to_string())?;
    let request = String::from_utf8_lossy(&buffer[..count]);
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| "fixture.server-request".to_string())?;
    let relative = if target == "/" {
        PathBuf::from("index.html")
    } else {
        PathBuf::from(target.trim_start_matches('/'))
    };
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("fixture.server-path".to_string());
    }
    let path = dist.join(&relative);
    let (status, body) = match fs::read(&path) {
        Ok(body) => ("200 OK", body),
        Err(_) => ("404 Not Found", b"not found".to_vec()),
    };
    let content_type = match path.extension().and_then(|value| value.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        _ => "application/octet-stream",
    };
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
        .map_err(|_| "fixture.server-write".to_string())?;
    stream
        .write_all(&body)
        .map_err(|_| "fixture.server-write".to_string())
}
