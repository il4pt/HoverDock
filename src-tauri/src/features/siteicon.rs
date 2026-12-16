use base64::Engine;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";

pub fn client() -> reqwest::Client {
    reqwest::Client::builder().user_agent(UA).timeout(std::time::Duration::from_secs(7)).build().unwrap_or_default()
}

async fn get(c: &reqwest::Client, url: &str) -> Option<(String, String, Vec<u8>)> {
    let r = c.get(url).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let final_url = r.url().to_string();
    let ty = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
    let b = r.bytes().await.ok()?.to_vec();
    Some((final_url, ty, b))
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_lowercase();
    let i = lower.find(&format!("{name}="))? + name.len() + 1;
    let rest = &tag[i..];
    let q = rest.chars().next()?;
    if q == '"' || q == '\'' {
        let end = rest[1..].find(q)?;
        Some(&rest[1..1 + end])
    } else {
        let end = rest.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(rest.len());
        Some(&rest[..end])
    }
}

fn icon_links(html: &str, base: &str) -> Vec<String> {
    let base = url::Url::parse(base).ok();
    let mut out: Vec<(u32, String)> = Vec::new();
    let lower = html.to_lowercase();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find("<link") {
        let start = pos + i;
        let end = lower[start..].find('>').map(|e| start + e + 1).unwrap_or(lower.len());
        let tag = &html[start..end];
        pos = end;
        let rel = attr(tag, "rel").unwrap_or("").to_lowercase();
        if !rel.split_whitespace().any(|r| r == "icon" || r == "apple-touch-icon" || r == "shortcut") || rel.contains("mask-icon") {
            continue;
        }
        let Some(href) = attr(tag, "href") else { continue };
        let sized = attr(tag, "sizes").and_then(|s| s.split('x').next()).and_then(|n| n.parse::<u32>().ok());
        let size = sized.unwrap_or(if rel.contains("apple-touch") { 180 } else if href.contains(".svg") { 128 } else { 16 });
        if let Some(u) = base.as_ref().and_then(|b| b.join(&href.replace("&amp;", "&")).ok()) {
            out.push((size, u.to_string()));
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|x| x.1).collect()
}

fn to_data_url(ty: &str, buf: &[u8]) -> Option<String> {
    if buf.len() < 60 || ty.contains("text/html") {
        return None;
    }
    let head = String::from_utf8_lossy(&buf[..buf.len().min(300)]).to_lowercase();
    if ty.contains("svg") || head.contains("<svg") {
        return Some(format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(buf)));
    }
    let img = image::load_from_memory(buf).ok()?;
    if img.width() < 12 {
        return None;
    }
    let img = if img.width() > 64 { img.resize(64, 64, image::imageops::FilterType::Lanczos3) } else { img };
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

pub async fn site_icon(page: &str) -> Option<String> {
    let page = url::Url::parse(page).ok()?;
    let c = client();
    let mut tries: Vec<String> = Vec::new();
    let html = get(&c, page.as_str()).await;
    let mut origins: Vec<String> = Vec::new();
    if let Some((u, ty, b)) = &html {
        if ty.contains("html") {
            let text = String::from_utf8_lossy(&b[..b.len().min(400_000)]).to_string();
            tries.extend(icon_links(&text, u));
        }
        if let Ok(x) = url::Url::parse(u) {
            origins.push(x.origin().ascii_serialization());
        }
    }
    origins.push(page.origin().ascii_serialization());
    let host = page.host_str().unwrap_or("");
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() >= 2 {
        origins.push(format!("https://{}", parts[parts.len() - 2..].join(".")));
    }
    origins.dedup();
    for o in &origins {
        for f in ["/apple-touch-icon.png", "/favicon.svg", "/favicon.ico"] {
            tries.push(format!("{o}{f}"));
        }
    }
    let mut seen = std::collections::HashSet::new();
    for t in tries.into_iter().filter(|t| seen.insert(t.clone())).take(12) {
        if t.starts_with("data:image/") {
            return Some(t);
        }
        if let Some((_, ty, b)) = get(&c, &t).await {
            if let Some(d) = to_data_url(&ty, &b) {
                return Some(d);
            }
        }
    }
    None
}
