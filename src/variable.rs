pub fn main() {
	println!("▼▼▼ 変数 ▼▼▼");

    // 普通の変数（不変）
    let port = 8080;
    println!("ポート番号: {}", port);

    // port = 3000; // 👈 これをコメントアウト解除するとエラーになります！

    // 書き換え可能な変数（可変）
    let mut request_count = 0;
    println!("リクエスト数: {}", request_count);

    request_count = 1; // mutがついているのでOK
    println!("リクエスト数(更新): {}", request_count);

    println!("▲▲▲ 変数 ▲▲▲");
    println!("");
}
