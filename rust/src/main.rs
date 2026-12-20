#![windows_subsystem = "windows"]
// Hosts Editor (Rust) — редактор файла hosts: записи, профили, бэкапы, flush DNS.
// Веб-интерфейс: http://localhost:5025
// Закрыли вкладку — процесс сам завершается через ~15 секунд (heartbeat).
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

const PORT: u16 = 5025;
const HOSTS: &str = r"C:\Windows\System32\drivers\etc\hosts";
static LAST_BEAT: AtomicU64 = AtomicU64::new(0);

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn touch() { LAST_BEAT.store(now_secs(), Ordering::SeqCst); }

fn data_dir() -> PathBuf {
    std::env::current_exe().ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[derive(Clone)]
struct Entry {
    ip: String,
    host: String,
    comment: String,
    enabled: bool,
}

fn read_hosts() -> String {
    std::fs::read_to_string(HOSTS).unwrap_or_default()
}

fn is_valid_ip(s: &str) -> bool {
    if s.parse::<std::net::Ipv4Addr>().is_ok() || s.parse::<std::net::Ipv6Addr>().is_ok() {
        return true;
    }
    false
}

fn parse_hosts(text: &str) -> (Vec<Entry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut header = Vec::new();
    let mut in_header = true;
    for line in text.lines() {
        let stripped = line.trim();
        if in_header && (stripped.is_empty() || stripped.starts_with('#')) {
            // проверим, не отключённая ли это запись (# ip host)
            let body = stripped.trim_start_matches('#').trim();
            let parts: Vec<&str> = body.split_whitespace().collect();
            let is_disabled_entry = parts.len() >= 2 && is_valid_ip(parts[0]);
            if !is_disabled_entry {
                if !stripped.is_empty() { header.push(line.to_string()); }
                continue;
            }
        }
        in_header = false;
        if stripped.is_empty() { continue; }
        let enabled = !stripped.starts_with('#');
        let body = stripped.trim_start_matches('#').trim().to_string();
        // отделяем комментарий в конце
        let (main, comment) = match body.find('#') {
            Some(p) => (body[..p].trim().to_string(), body[p + 1..].trim().to_string()),
            None => (body, String::new()),
        };
        let parts: Vec<&str> = main.split_whitespace().collect();
        if parts.len() >= 2 && is_valid_ip(parts[0]) {
            entries.push(Entry {
                ip: parts[0].to_string(),
                host: parts[1].to_string(),
                comment,
                enabled,
            });
        }
    }
    (entries, header)
}

fn build_hosts(entries: &[Entry], header: &[String]) -> String {
    let mut lines: Vec<String> = header.to_vec();
    if !header.is_empty() { lines.push(String::new()); }
    for e in entries {
        let mut line = format!("{}\t{}", e.ip, e.host);
        if !e.comment.is_empty() { line.push_str(&format!("\t# {}", e.comment)); }
        if !e.enabled { line = format!("# {}", line); }
        lines.push(line);
    }
    let mut out = lines.join("\r\n");
    out.push_str("\r\n");
    out
}

fn write_hosts(text: &str) -> Result<(), String> {
    let backup = data_dir().join("hosts_backup.txt");
    let _ = std::fs::copy(HOSTS, backup);
    std::fs::write(HOSTS, text).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            "Нет прав на запись — запустите от имени администратора".to_string()
        } else {
            e.to_string()
        }
    })
}

fn can_write_hosts() -> bool {
    std::fs::OpenOptions::new().append(true).open(HOSTS).is_ok()
}

fn flush_dns() -> (bool, String) {
    let mut cmd = Command::new("ipconfig");
    cmd.args(["/flushdns"]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(o) if o.status.success() => (true, "Кэш DNS очищен".into()),
        _ => (false, "Ошибка ipconfig".into()),
    }
}

// профили: name \t путь_к_файлу профиля? Проще: каталог profiles/<name>.txt
fn profiles_dir() -> PathBuf {
    let d = data_dir().join("hosts_profiles");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn profile_names() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(profiles_dir()) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(stripped) = n.strip_suffix(".txt") { out.push(stripped.to_string()); }
        }
    }
    out.sort();
    out
}

fn safe_name(name: &str) -> Option<String> {
    let clean: String = name.chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .collect();
    let clean = clean.trim().to_string();
    if clean.is_empty() || clean.len() > 60 { None } else { Some(clean) }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn state_json() -> String {
    let (entries, _header) = parse_hosts(&read_hosts());
    let e: Vec<String> = entries.iter().map(|x| format!(
        "{{\"ip\":\"{}\",\"host\":\"{}\",\"comment\":\"{}\",\"enabled\":{}}}",
        esc(&x.ip), esc(&x.host), esc(&x.comment), x.enabled)).collect();
    let profiles: Vec<String> = profile_names().iter().map(|p| format!("\"{}\"", esc(p))).collect();
    format!("{{\"entries\":[{}],\"admin\":{},\"profiles\":[{}]}}",
            e.join(","), can_write_hosts(), profiles.join(","))
}

fn read_request(stream: &mut TcpStream) -> (String, String, Vec<u8>) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    let mut headers_end = None;
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if headers_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") { headers_end = Some(pos); }
                }
                if let Some(pos) = headers_end {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_string();
                    let clen: usize = head.lines()
                        .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok()))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + clen {
                        let line = head.lines().next().unwrap_or("").to_string();
                        let mut p = line.split_whitespace();
                        return (p.next().unwrap_or("").into(), p.next().unwrap_or("/").into(),
                                buf[pos + 4..pos + 4 + clen].to_vec());
                    }
                }
            }
            Err(_) => break,
        }
    }
    (String::new(), String::new(), Vec::new())
}

fn send(stream: &mut TcpStream, ctype: &str, body: &[u8]) {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
                       ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn send_result(stream: &mut TcpStream, ok: bool, message: &str) {
    send(stream, "application/json; charset=utf-8",
         format!("{{\"ok\":{},\"message\":\"{}\"}}", ok, esc(message)).as_bytes());
}

fn json_get(body: &[u8], key: &str) -> String {
    let s = String::from_utf8_lossy(body);
    let pat = format!("\"{}\":\"", key);
    if let Some(pos) = s.find(&pat) {
        let rest = &s[pos + pat.len()..];
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(n) = chars.next() { out.push(if n == 'n' { '\n' } else { n }); }
            } else if c == '"' { break; } else { out.push(c); }
        }
        return out;
    }
    String::new()
}

fn json_int(body: &[u8], key: &str) -> Option<usize> {
    let s = String::from_utf8_lossy(body);
    let pat = format!("\"{}\":", key);
    s.find(&pat).and_then(|pos| {
        s[pos + pat.len()..].trim_start()
            .chars().take_while(|c| c.is_ascii_digit()).collect::<String>()
            .parse().ok()
    })
}

const HTML: &str = include_str!("index.html");

fn main() {
    touch();
    #[cfg(windows)]
    unsafe {
        extern "system" {
            fn GetConsoleWindow() -> *mut core::ffi::c_void;
            fn ShowWindow(hwnd: *mut core::ffi::c_void, cmd: i32) -> i32;
        }
        let w = GetConsoleWindow();
        if !w.is_null() { ShowWindow(w, 0); }
    }
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(400));
        let _ = Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &format!("http://localhost:{}", PORT)])
            .spawn();
    });
    thread::spawn(|| loop {
        thread::sleep(Duration::from_secs(3));
        if now_secs().saturating_sub(LAST_BEAT.load(Ordering::SeqCst)) > 15 {
            std::process::exit(0);
        }
    });

    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
        thread::spawn(move || {
            let (method, path, body) = read_request(&mut stream);
            let path = path.split('?').next().unwrap_or("/").to_string();
            match (method.as_str(), path.as_str()) {
                ("GET", "/") => { touch(); send(&mut stream, "text/html; charset=utf-8", HTML.as_bytes()); }
                ("GET", "/api/heartbeat") => { touch(); send(&mut stream, "application/json", b"{\"ok\":true}"); }
                ("GET", "/api/state") => {
                    send(&mut stream, "application/json; charset=utf-8", state_json().as_bytes());
                }
                ("POST", "/api/add") => {
                    let ip = json_get(&body, "ip");
                    let host = json_get(&body, "host");
                    let comment = json_get(&body, "comment");
                    if !is_valid_ip(&ip) { send_result(&mut stream, false, "Некорректный IP"); return; }
                    if host.is_empty() || host.contains(' ') { send_result(&mut stream, false, "Некорректное имя хоста"); return; }
                    let (mut entries, header) = parse_hosts(&read_hosts());
                    entries.push(Entry { ip, host, comment, enabled: true });
                    match write_hosts(&build_hosts(&entries, &header)) {
                        Ok(_) => send_result(&mut stream, true, "Сохранено (бэкап: hosts_backup.txt)"),
                        Err(e) => send_result(&mut stream, false, &e),
                    }
                }
                ("POST", "/api/toggle") | ("POST", "/api/delete") => {
                    let idx = match json_int(&body, "index") {
                        Some(i) => i, None => { send_result(&mut stream, false, "Нет индекса"); return; }
                    };
                    let (mut entries, header) = parse_hosts(&read_hosts());
                    if idx >= entries.len() { send_result(&mut stream, false, "Нет такой записи"); return; }
                    if path == "/api/toggle" {
                        entries[idx].enabled = !entries[idx].enabled;
                    } else {
                        entries.remove(idx);
                    }
                    match write_hosts(&build_hosts(&entries, &header)) {
                        Ok(_) => send_result(&mut stream, true, "Сохранено"),
                        Err(e) => send_result(&mut stream, false, &e),
                    }
                }
                ("POST", "/api/flushdns") => {
                    let (ok, msg) = flush_dns();
                    send_result(&mut stream, ok, &msg);
                }
                ("POST", "/api/restore") => {
                    let backup = data_dir().join("hosts_backup.txt");
                    if !backup.exists() { send_result(&mut stream, false, "Бэкапа пока нет"); return; }
                    match std::fs::copy(&backup, HOSTS) {
                        Ok(_) => send_result(&mut stream, true, "Восстановлено из бэкапа"),
                        Err(_) => send_result(&mut stream, false, "Нет прав — запустите от имени администратора"),
                    }
                }
                ("POST", "/api/profile/save") => {
                    let name = match safe_name(&json_get(&body, "name")) {
                        Some(n) => n, None => { send_result(&mut stream, false, "Некорректное имя профиля"); return; }
                    };
                    let path = profiles_dir().join(format!("{}.txt", name));
                    match std::fs::write(&path, read_hosts()) {
                        Ok(_) => send_result(&mut stream, true, &format!("Профиль «{}» сохранён", name)),
                        Err(e) => send_result(&mut stream, false, &e.to_string()),
                    }
                }
                ("POST", "/api/profile/apply") => {
                    let name = match safe_name(&json_get(&body, "name")) {
                        Some(n) => n, None => { send_result(&mut stream, false, "Нет такого профиля"); return; }
                    };
                    let path = profiles_dir().join(format!("{}.txt", name));
                    let content = match std::fs::read_to_string(&path) {
                        Ok(c) => c, Err(_) => { send_result(&mut stream, false, "Нет такого профиля"); return; }
                    };
                    match write_hosts(&content) {
                        Ok(_) => send_result(&mut stream, true, &format!("Профиль «{}» применён (бэкап сохранён)", name)),
                        Err(e) => send_result(&mut stream, false, &e),
                    }
                }
                _ => { let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"); }
            }
        });
    }
}
