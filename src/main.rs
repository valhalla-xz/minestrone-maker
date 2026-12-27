use std::{env, fs, process::ExitCode};

const ITEMS: &[(&str, u32, &str, &str)] = &[
    ("玉ねぎ", 40, "g", "1 cm角"),
    ("にんじん", 20, "g", "1 cm角"),
    ("じゃがいも", 40, "g", "皮をむいて1 cm角"),
    ("キャベツ", 30, "g", "一口大"),
    ("ベーコン", 15, "g", "1 cm幅"),
    ("オリーブ油", 3, "mL", "炒め用"),
    ("水", 120, "mL", "煮込み用"),
    ("顆粒コンソメ", 2, "g", "塩分に応じて調整"),
    ("カットトマト缶", 100, "g", "汁ごと使う"),
];

fn servings(s: &str) -> Result<u32, String> {
    s.parse::<u32>()
        .ok()
        .filter(|n| (1..=100).contains(n))
        .ok_or_else(|| "人数は1〜100の整数で指定してください".into())
}

fn render(n: u32) -> String {
    let mut rows = String::new();
    for &(name, q, unit, prep) in ITEMS {
        rows.push_str(&format!(
            "<tr><th>{name}</th><td><b data-q='{q}'>{}</b> {unit}</td><td>{prep}</td></tr>\n",
            q * n
        ));
    }
    include_str!("recipe.html")
        .replace("@rows", &rows)
        .replace("@count", &n.to_string())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() > 2 || matches!(args.first().map(String::as_str), Some("-h" | "--help")) {
        let usage = "使い方: minestrone [人数 1〜100] [出力先.html]";
        if args.len() > 2 {
            return Err(usage.into());
        }
        println!("{usage}");
        return Ok(());
    }
    let n = servings(args.first().map_or("4", String::as_str))?;
    let path = args.get(1).map_or("minestrone.html", String::as_str);
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{path}: {e}（既存ファイルは上書きしません）"))?;
    file.write_all(render(n).as_bytes())
        .map_err(|e| e.to_string())?;
    println!("{n}人分のレシピ表を作成しました。ブラウザで {path} を開いてください。");
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        for s in ["0", "101", "-1", "2.5", "abc"] {
            assert!(servings(s).is_err())
        }
        for n in [1, 100] {
            assert_eq!(servings(&n.to_string()), Ok(n))
        }
    }
    #[test]
    fn scale() {
        let html = render(6);
        assert!(html.contains(">600</b> g"));
        assert!(html.contains(">720</b> mL"));
        assert!(!html.contains("@count"));
    }
}
