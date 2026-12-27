# minestrone-maker

ミネストローネの材料と作り方を、オフラインで使えるHTMLに出力するRust製CLIです。外部クレートは不要です。

```sh
cargo run --release --locked -- 6 dinner.html
```

dinner.html をブラウザで開き、＋と−で人数を調整します。印刷メニューでPDFにも保存できます。変更は再読み込みで初期値に戻ります。

引数は人数（1〜100、既定4）、保存先（既定 minestrone.html）の順です。既存ファイルは保護されます。

## 開発

```sh
cargo test --locked
cargo build --release --locked
```

[最新版のレシピ表とLinux版をダウンロード](https://github.com/valhalla-xz/minestrone-maker/releases/latest)
