// 批量重命名的小脑筋喵~ 用 {} 写一个模式，整排名字就自己长出来啦
use crate::fsx;
use std::path::{Path, PathBuf};

/// 把「名字.后缀」拆开，文件夹和点文件整个都算名字喵~
fn split_name(name: &str, is_dir: bool) -> (&str, &str) {
    if is_dir {
        return (name, "");
    }
    match name.rfind('.') {
        Some(pos) if pos > 0 => (&name[..pos], &name[pos + 1..]),
        _ => (name, ""),
    }
}

/// 模式里已经自带后缀了吗？（`{ext}` 或者字面的 `.png` 都算）
fn has_suffix(pattern: &str) -> bool {
    if pattern.contains("{ext}") {
        return true;
    }
    match pattern.rfind('.') {
        Some(pos) if pos + 1 < pattern.len() => {
            let tail = &pattern[pos + 1..];
            !tail.contains('{') && !tail.contains('}')
        }
        _ => false,
    }
}

/// 数一数一个数字有几位，`{20}` 就补零到两位喵~
fn digits(value: usize) -> usize {
    let mut n = value;
    let mut count = 1;
    while n >= 10 {
        n /= 10;
        count += 1;
    }
    count
}

/// 单个小指令变成一段文字：`{n}`、`{20:5:3}`、`{name}`、`{ext}`、`{count}`
fn token_value(token: &str, index: usize, total: usize, stem: &str, ext: &str) -> Result<String, String> {
    let token = token.trim();
    if token.is_empty() {
        return Err("{} 里面空空的喵，写点东西吧".into());
    }
    match token {
        "name" => return Ok(stem.to_string()),
        "ext" => return Ok(ext.to_string()),
        "count" => return Ok(total.to_string()),
        _ => {}
    }
    let parts: Vec<&str> = token.split(':').collect();
    let head = parts[0].trim();
    // `{n}` 是纯序号，`{20}` 这种数字顺便决定补零几位喵~
    let mut pad = 0;
    let mut start = 0usize;
    if !head.eq_ignore_ascii_case("n") {
        let limit: usize = head
            .parse()
            .map_err(|_| format!("{{{token}}} 看不懂喵，{} 里只能写数字、n、name、ext、count", "{}"))?;
        pad = digits(limit);
    }
    if let Some(raw) = parts.get(1) {
        let raw = raw.trim();
        if !raw.is_empty() {
            start = raw.parse().map_err(|_| format!("{{{token}}} 的起点要是数字喵"))?;
        }
    }
    if let Some(raw) = parts.get(2) {
        let raw = raw.trim();
        if !raw.is_empty() {
            pad = raw.parse().map_err(|_| format!("{{{token}}} 的补零位数要是数字喵"))?;
        }
    }
    let value = start + index;
    Ok(if pad > 0 { format!("{value:0pad$}") } else { value.to_string() })
}

/// 把模式套到第 index 个名字上喵~
pub fn target_name(pattern: &str, index: usize, total: usize, name: &str, is_dir: bool) -> Result<String, String> {
    let (stem, ext) = split_name(name, is_dir);
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                let mut token = String::new();
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    token.push(inner);
                }
                if !closed {
                    return Err("{} 没有关好喵，缺一个 }".into());
                }
                out.push_str(&token_value(&token, index, total, stem, ext)?);
            }
            '}' => return Err("多出来一个 } 喵".into()),
            _ => out.push(ch),
        }
    }
    // 文件没写后缀就自动接上原来的后缀，省得每次都要写 {ext} 喵~
    if !is_dir && !ext.is_empty() && !has_suffix(pattern) {
        out.push('.');
        out.push_str(ext);
    }
    Ok(out)
}

/// 一次算好整排名字，顺便看看有没有重名或者撞上现成的东西喵~
pub fn plan(paths: &[PathBuf], pattern: &str) -> Result<Vec<(String, String)>, String> {
    if pattern.trim().is_empty() {
        return Err("先写个模式吧，比如 {n} 或 {name}-{20}".into());
    }
    let total = paths.len();
    let mut out: Vec<(String, String)> = Vec::with_capacity(total);
    for (index, path) in paths.iter().enumerate() {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let is_dir = fsx::is_real_dir(path);
        let target = target_name(pattern, index, total, &name, is_dir)?;
        if target.is_empty() || target == "." || target == ".." || target.contains('/') || target.contains('\0') {
            return Err(format!("「{target}」不能当文件名喵"));
        }
        out.push((name, target));
    }
    let names: Vec<&str> = out.iter().map(|(name, _)| name.as_str()).collect();
    for (index, (_, target)) in out.iter().enumerate() {
        // 自己叫自己不算撞车喵~
        if target == &out[index].0 {
            continue;
        }
        if out.iter().enumerate().any(|(other, (_, name))| other != index && name == target) {
            return Err(format!("「{target}」撞上同一批里的另一位喵，换个起点或模式吧"));
        }
        if names.contains(&target.as_str()) {
            return Err(format!("「{target}」是这批里某个的原名喵，换个模式吧"));
        }
        let parent = paths[index].parent().unwrap_or(Path::new(""));
        if fsx::lexists(&parent.join(target)) {
            return Err(format!("「{target}」已经存在啦喵"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_sequence_keeps_suffix() {
        assert_eq!(target_name("{n}", 0, 3, "a.txt", false).unwrap(), "0.txt");
        assert_eq!(target_name("{n}", 2, 3, "a.txt", false).unwrap(), "2.txt");
    }

    #[test]
    fn numeric_limit_pads_zero() {
        assert_eq!(target_name("{20}", 3, 21, "a.txt", false).unwrap(), "03.txt");
        assert_eq!(target_name("{200:5}", 1, 3, "a.txt", false).unwrap(), "006.txt");
    }

    #[test]
    fn custom_suffix_and_tokens() {
        assert_eq!(target_name("photo-{10}", 1, 3, "a.png", false).unwrap(), "photo-01.png");
        assert_eq!(target_name("{name}-{count}", 0, 7, "a.txt", false).unwrap(), "a-7.txt");
        assert_eq!(target_name("{name}.{ext}", 0, 2, "x.tar.gz", false).unwrap(), "x.tar.gz");
        assert_eq!(target_name("{20}.md", 0, 2, "x.txt", false).unwrap(), "00.md");
    }

    #[test]
    fn folders_keep_whole_name() {
        assert_eq!(target_name("dir-{n}", 1, 3, "old.name", true).unwrap(), "dir-1");
    }

    #[test]
    fn broken_patterns_are_rejected() {
        assert!(target_name("{n", 0, 1, "a.txt", false).is_err());
        assert!(target_name("{wat}", 0, 1, "a.txt", false).is_err());
        assert!(target_name("}", 0, 1, "a.txt", false).is_err());
    }
}
